Internal. Not for publication.

# Telcoin Network and post-quantum cryptography: review of the plan and next steps

Date: 3 December 2026.
Describes: mainnet v1.0.0, commit `b70e685c1`.
Status: draft for review.

Citations name a research file and its section: inventory = `research/crypto-inventory.md`, feasibility = `research/hybrid-feasibility.md`, signatures = `research/validator-signatures.md`, accounts = `research/accounts-and-dependencies.md`, landscape = `research/landscape-2026-12.md`, strategy = `research/input-technical-strategy-2026-12.md`.
In accounts, "C.9" means Part C, item 9, and "A5" a row of table A1.

**How to read this report.** Section 1 holds the summary and decisions, sections 6 and 7 the gaps and next steps, the rest the evidence.
A *network upgrade* (in the code, a fork) is a change of protocol rules that every node switches on at a set epoch, shipped in a node release; mainnet builds cannot yet schedule one (gap 3).

## 1. Summary and decisions needed

Mainnet v1.0.0, as released, chains its records with 256-bit hashes, which a quantum computer only weakens, but all its authority rests on elliptic-curve signatures it would break (section 3).
Mainnet builds cannot yet schedule a network upgrade, new nodes have no trusted checkpoint, and mainnet block production was not observed for this review.
On published evidence the network is in the Warning scenario; a classical break of 256-bit curves is a scenario to plan for, not an established fact (section 4).

The direction holds: validators add post-quantum signatures beside BLS by network upgrade, as hybrid BLS and ML-DSA-65 in the strategy's proposal, and accounts follow Ethereum, as the one-pager says, the strategy's "independently of Ethereum's upgrade schedule" being narrowed in section 5 (sections 8, 10).
Two premises fail.
The strategy's chance to start "at genesis" has passed, so history before the upgrade must be frozen by hash under the first post-quantum-signed epoch record (feasibility A3).
This review began from the working assumption that registering post-quantum keys needs a new precompile or a registry code swap; it needs neither, because a separate contract can take them now (feasibility B.3).
The largest exposures are the governance multisig and release signing, which a classical curve break would also open and which can be hardened without any network upgrade (section 6).
Telcoin should lead there, on validator keys, on the trust anchor for new nodes and on the emergency plan, and follow Ethereum on account and transaction formats.

Decisions needed, with this report's recommendation:

1. **Governance multisig.** Add a delay guard and a timelock vault, and give the validator and reserve Safes their own owners?
   Yes, after a testnet trial.
   Owner: to be named.
2. **Release signing.** Publish a second, post-quantum signature with every release now, require it once a script release can verify it, and confirm which keys the scripts should trust?
   Yes.
   Owner: to be named.
3. **Fork gate.** Ship the mainnet fork-gate machinery, dormant, in the next ordinary release?
   Yes: it puts machinery that has never run on mainnet into production; an emergency path also needs the emergency code shipped dormant behind its own gate (decision 7).
   Owner: to be named.
4. **Key registration.** Register validators' post-quantum keys through a separate contract rather than a registry code swap?
   Yes, now.
   Owner: to be named.
5. **Trusted checkpoint.** Pin a recent epoch-record digest in each release?
   Yes.
   Owner: to be named.
6. **First upgrade.** Hybrid epoch records and consensus results first, or everything at once?
   Records and results first, armed only when every eligible validator's key is registered and checked, with keyed-first committee selection in the arming release.
   Owner: to be named.
7. **Emergency authority.** Name who decides, and how operators are reached, if governance or release keys are suspect?
   Yes, now; the rehearsed re-key upgrade and the account freeze ship dormant once a release carries the fork gate (decision 3).
   Owner: to be named.
8. **Accounts and wording.** Follow Ethereum on accounts, with ERC-4337 pilots now, and adopt section 13's claims and triggers?
   Yes.
   Owner: to be named.

## 2. The three talking points, reviewed

Each point is true in part, and each leaves out a signature scheme that a quantum computer would break.

**1.** "Consensus uses blake3 hashing and deterministic subdags for settlement."

*Holds.*
Consensus records are chained with BLAKE3, which quantum attacks only weaken, and every executed block carries the hash of the consensus record that ordered it (inventory A1, A7; landscape C).

*Missing.*
Authority over that record rests on BLS12-381 signatures: votes make certificates, leaders' signatures seed the order within a round, and new nodes accept BLS-signed epoch records with no trusted checkpoint (inventory A2, A3).

*Print:* "Consensus records are chained with the 256-bit hash function BLAKE3, and every executed block records the hash of the consensus record that ordered it" (inventory A7), noting that forged signatures could still present a competing history.
Drop "deterministic sub-DAG": it describes agreement among honest nodes, not resistance to forgery.

**2.** "We will move with the larger EVM ecosystem to ensure post-quantum resistance."

*Holds.*
Accounts use secp256k1 ECDSA and Ethereum's address derivation unchanged (inventory B1, B8).

*Missing.*
It covers accounts only; validator and node cryptography is Telcoin's own (inventory Part A, C.5).
Following Ethereum takes network upgrades, which mainnet builds cannot yet schedule; every node refuses EIP-7702 and blob transactions at three checks, and two optional edge screens can refuse them earlier (inventory B2, B4, B9).

*Print:* "Ordinary accounts are controlled by secp256k1 signatures, exactly as on Ethereum" (inventory B8), then the commitment to follow Ethereum, without "ensure".

**3.** "Consensus is agnostic so the worst case is we would add another post-quantum VM."

*Holds.*
Consensus orders transactions as opaque bytes, so a new account signature leaves headers, votes and certificates unchanged (inventory B5).

*Missing.*
Validators recover every transaction's ECDSA signer before voting (`crates/batch-validator/src/validator.rs:108-166`) and read the committee from a contract (`crates/tn-reth/src/env/epoch.rs:283-290`) (inventory B5).
Nor is consensus agnostic about its own cryptography: 78 to 94 non-test Rust files name a concrete BLS type, depending on how in-file test modules and supporting paths are counted (inventory A6; feasibility A1).
A second VM does not reach the exposure, which is in signature schemes; the real worst case is a break before migration (section 12).

*Print:* "Ordering and execution are separate layers, so a new account signature changes how nodes check transactions, not the ordering protocol" (adapted from inventory B8).

**Another angle.** Ten validators make a coordinated key change tractable (inventory A4) but give no safety in numbers: one machine could take every key in turn (landscape C).

## 3. What protects what today

The table condenses inventory A1, B1 and C.1 for the network as released in v1.0.0; EVM state, chained with Keccak-256 (`crates/tn-reth/src/evm/block.rs:2148-2153`; inventory B1), only weakens.
*Breaks* means a forgery or a recovered secret key; *weakens*, a smaller margin that still holds.
The classical column assumes the advance reaches that row's curve (section 4).

| Part | Mechanism | Primitive | Large quantum computer | Classical curve break | Load-bearing line |
|---|---|---|---|---|---|
| Consensus record chain | Each digest covers its parent | BLAKE3-256 | weakens | none known | `crates/types/src/primary/block.rs:67-80` |
| Votes and certificates | 7 of 10 votes aggregated | BLS12-381 | breaks | breaks | `crates/types/src/primary/certificate.rs:225-292` |
| Epoch records (a new node's trust) | 7 of 10, or 5 of a committee the record shrinks to 7 | BLS12-381 | breaks | breaks | `crates/storage/src/epoch_records.rs:401-417`; `crates/types/src/primary/epoch.rs:85-111,145-162` |
| Consensus results (tip for non-voters) | 4 of 10 signers | BLS12-381 | breaks | breaks | `crates/consensus/primary/src/network/handler.rs:706-771` |
| Randomness (shuffle, `PREVRANDAO`, ordering) | Hash of seed signatures | Keccak-256 over BLS12-381 | breaks (predictable) | breaks | `crates/types/src/primary/seed_chain.rs:115-124` |
| Transactions and accounts | Signer recovered before voting | secp256k1 ECDSA | breaks once an account signs | breaks once signed | `crates/batch-validator/src/validator.rs:351-374` |
| Registry validator keys | Never replaced | BLS12-381 | breaks | breaks | `tn-contracts/src/consensus/ConsensusRegistry.sol:1161` |
| Governance multisig (sole minter; holds 99,914,983,000 TEL) | 3 of 7 owners | secp256k1 ECDSA, most likely | breaks once three owners have signed | breaks once signed | `chain-configs/mainnet/genesis.yaml:34-35` |
| Node-link secrecy | TLS 1.3 key exchange | X25519MLKEM768 | none known (v1.0.0 peers) | none known | `rustls-0.23.46/src/crypto/aws_lc_rs/mod.rs:254-262` |
| Node-link identity | Certificate, identity, records, gossip | P-256, Ed25519, BLS12-381 | breaks | breaks | `crates/config/src/keys.rs:603-609` |

Every *breaks* is a signature or a public key; hashes and symmetric encryption only weaken (landscape C; inventory A1).
One BLS key per validator signs votes, epoch records, consensus results and seeds, and yields the node's network identity (inventory A7, C.5); four such keys move the tip that non-voting nodes follow, and five of any one ten-member committee certify a false epoch record, and so a false history, that a node syncing from genesis would accept (inventory A1, A3).
Five, not seven, because a record may name a committee shrunk to seven of the ten handed over, and its quorum is counted against that smaller committee (`crates/types/src/primary/epoch.rs:85-111,145-162`); the 7-of-10 quorum for ordinary certificates is unaffected.

## 4. What "the day it arrives" could mean: four scenarios

| Scenario | Forgeable | Still holds | Signal it has started |
|---|---|---|---|
| **Warning**: a large quantum computer after years of visible progress | Nothing yet; later, as in Sudden | Everything, though published public keys stay on record (accounts C.11) | Demonstrations nearing the 1,200 to 1,450 logical qubits secp256k1 needs; the largest today run tens (landscape C) |
| **Sudden**: a large quantum computer with little notice | BLS12-381 validator signatures, secp256k1 accounts, Ed25519 node identities (landscape C) | BLAKE3 and Keccak-256 hash links (landscape C); node-link sessions while ML-KEM-768 holds (inventory C.6) | Perhaps nothing public before forged transactions or a competing epoch-record chain (inventory A3) |
| **Curve break**: a classical attack on elliptic curves | On one cryptographer's reading, 256-bit curves: P-256 (node-link certificates) and Ed25519, and by inference secp256k1; the X25519 half of the node-link key exchange too (landscape B; inferred) | Hashes; node-link sessions, which ML-KEM-768 keeps secret (inventory C.6); BLS12-381 is unknown: its signature groups have a 255-bit order, the same size class (`blst-0.3.16/blst/src/consts.c:28-31`), so plan for it holding and for it falling, which makes this Sudden (inferred) | A published attack, or an agency or vendor naming a curve |
| **Lattice break**: ML-DSA or ML-KEM fails after migration | Post-quantum validator signatures used alone | A classical signature kept alongside, hash-based signatures, hashes (inferred) | An improvement of the 30 November attack, which reviewers expect, that reaches ML-KEM or ML-DSA parameters (landscape B) |

This week's evidence (landscape B).
The 30 November lattice papers describe an impractical quantum attack on ML-KEM and ML-DSA; their repository's summary does not mention elliptic curves, and the papers themselves were not read (primary).
The 2 December US joint statement names no algorithm and says the advances "do not present an immediate and widespread threat" (primary).
The NSA advisory's list covers all three of the network's signature schemes by category, but its text could not be opened and it may only restate long-standing NSA policy (secondary).
No public attack on 256-bit curves was found on 3 December; on published evidence the network is in Warning, and Curve break is a low-confidence scenario to plan for (inferred).

## 5. The December 2026 strategy document, claim by claim

Mainnet v1.0.0 was released with BLS-only committee keys, so every "at genesis" step in the document is now an upgrade to a launched network.

| Claim (section) | Verdict | What is true instead |
|---|---|---|
| Consensus cryptography can change without fundamentally altering the EVM (1) | Holds with a correction | Committee keys come from the registry, proof of possession uses an EVM precompile, the seed feeds `PREVRANDAO`; transaction formats are untouched (feasibility A6) |
| Hybrid consensus at genesis (2, recommendation) | Does not hold for the launched network | Genesis is BLS-only (`crates/types/src/genesis.rs:149`); the aim becomes the first cryptography upgrade (feasibility A3) |
| BLS key 48 bytes, signature 96 (2) | Wrong | Swapped: those are the other BLS variant's sizes (`crates/types/src/crypto/bls_signature.rs:87-90`; `crates/types/src/crypto/bls_public_key.rs:94`; signatures D.1) |
| 23,259 bytes per certificate at ten validators (2) | Holds with a correction | Right only by coincidence: the BLS term is 48 bytes too high and framing is left out; it omits the rate (about 670 KiB/s per validator) and the 12,000-byte gossip limit no hybrid certificate fits (signatures C.3, C.5, D.2) |
| No need to wait for aggregation (2) | Holds with a correction | At 10 to 25 validators, with three transport and archive changes; not at 100 (section 8) |
| Node sync: "verify PQ certificates back to genesis" (3) | Does not hold for the launched network | History is frozen by hash under the first post-quantum-signed epoch record, anchored by keys pinned in a release (feasibility A3) |
| ML-DSA precompile; smart accounts (4) | Holds with a correction | Smart accounts work today through ERC-4337, with unaudited verifiers (accounts B path 1); validator keys need no precompile (feasibility B.3) |
| Hybrid ML-KEM-768 key exchange (5) | Holds | v1.0.0 nodes negotiate it (shown on the locked library versions); authentication stays classical (inventory C.3, C.4) |
| Avoiding Ethereum's problems (6) | Holds with a correction | Except the genesis row: history needs no migration, only the pinned anchor (feasibility A3) |
| Accounts "independently of Ethereum's upgrade schedule" (recommendation) | Holds with a correction | Smart accounts need no upgrade, but formats should follow Ethereum; lead only where Telcoin alone can act: validator keys, trust anchors, governance keys, release signing, the emergency plan (this report's judgement; account stances from accounts B, "Follow, anticipate or lead") |

Its section 7 priority table:

| Strategy row (priority, rating) | This review |
|---|---|
| PQ key registration, genesis configuration (P0, Medium) | First, with no upgrade, through a separate contract (section 7, step 4); genesis configuration becomes a pinned key snapshot (feasibility A3, B.3, B.7) |
| Hybrid consensus and epoch certificates (P0, High) | Split: stage 1, epoch records and consensus results, 13.5 to 24 engineer-weeks; stage 2, votes and certificates, 6 to 13 including load tests; neither counts the contract side, library evaluation, audit, rehearsal, or a redesign the load tests may force at larger committees (feasibility A4, A5) |
| PQ-secured registry and governance (P0, Medium–high) | High: a registry code swap is more than eight engineer-weeks, with no mainnet swap path; governance is account work (feasibility B.8) |
| Independent audit (P0, High) | Agree, with the pinned anchor in scope (feasibility A6) |
| ML-DSA precompile (P1, Medium) | Medium, off the validator critical path (feasibility B.3, B.8) |
| Quantum-resistant smart account standard (P1, Medium) | Follow: ERC-4337 pilots now, production after an audited verifier (section 10) |
| PQ treasury and stablecoin administration (P1, Medium) | Sooner: the governance multisig ranks first by consequence (section 6) |
| Hybrid validator communications (P1, Medium–high) | Key exchange done; peer identity later (inventory C.3; feasibility A2 item 11) |
| Efficient PQ signature aggregation (P2, High) | As for "no need to wait for aggregation" above (section 8) |
| Native PQ transaction types (P2, High) | Follow Ethereum (section 10) |
| Ecosystem and bridge migration (P2, High) | Bridge settings can be hardened now (accounts C.7) |

Keep the document's spine: hybrid, not replacement; ML-DSA-65; both signatures required; individual signatures rather than aggregation, affordable for ten validators once the transport changes (signatures Recommendation 5); post-quantum authority over the whole chain of trust; and no claim that the whole network is quantum-proof.

It omits hash-based signatures for long-lived root keys (signatures Recommendation 2), and a trusted checkpoint, since it planned to verify history from genesis instead (its section 3; feasibility A3).
It lists post-quantum release signing but gives it no priority, though every pinned anchor rests on it (feasibility A3).
It assumes validator key rotation exists; it does not (feasibility B.2).
It treats governance in general terms and misses the specific exposure: a three-of-seven multisig that holds 99.9% of supply, is the only minter and owns the registry (section 6).
It flags randomness for review but does not say that ML-DSA cannot replace the unique BLS seed signature (section 9).

## 6. Gaps, ranked

Ranked by consequence, then by how cheaply each gap closes; the ranking is this report's judgement.
Sizes follow feasibility A2: S is under one engineer-week, M one to three.

| # | Gap | What it allows | Fix: upgrade needed; size | Evidence |
|---|---|---|---|---|
| 1 | Governance multisig: three of seven owners, most likely secp256k1 keys, no delay or guard, the same owners as twenty other Safes | Three forged owner signatures reach the multisig's 99,914,983,000 TEL and, through the twenty Safes and ownership of the registry, 99,999,983,000 in all, plus minting, fee income and the choice of validators | Delay guard, timelock vault, separate owners: no (moving mint and fee income: yes); not estimated | accounts C.1 to C.3 |
| 2 | Release signing: Ed25519, threshold one | One forged signature, plus a way to deliver files, puts chosen code on every updating validator | Two signatures, one post-quantum: no; not estimated | accounts C.9 |
| 3 | Mainnet builds compile no fork comparison, so cannot yet schedule an upgrade; a node on the wrong schedule is caught only when it diverges | Every fix that needs an upgrade waits for gate machinery never run on mainnet; in an emergency, only code already in the binary can be armed quickly | Mainnet fork gate, shipped dormant: no (arming it is the upgrade); S; emergency code likewise (section 7) | inventory B4; feasibility A2 item 0; `crates/types/src/forks.rs:244-248,940-955` |
| 4 | New nodes trust BLS-signed epoch records to genesis, with no trusted checkpoint; consensus results need 4 of 10 | Five recovered keys of any past committee of ten certify a false epoch record, because a record may shrink its committee to seven, whose quorum is five | Trusted checkpoint: no, M (post-upgrade sizing); then hybrid records and pinned keys: yes, with a quorum rule designed for them: counting against the record's own committee keeps the five-key weakness, while counting against the committee handed over stalls the record chain once governance ejections leave too few signers, which is why the code tolerates the shrink | inventory A3; feasibility A3; `crates/types/src/primary/epoch.rs:85-111,118-162` |
| 5 | No post-quantum validator keys; a key changes only by exit and a second stake | Recovered BLS keys sign live votes: halt, equivocate, shape ordering | Register keys: no, about 2 to 6 engineer-weeks; nodes reading and signing with them: yes, within the first upgrade (section 7, step 4) | feasibility B.2, B.3, B.7 |
| 6 | No emergency plan found: no decision-maker if governance or release keys are suspect, no prepared re-key upgrade | Days lost while a forger acts | Name the group; rehearse the re-key upgrade: yes; M | feasibility B.6, B.7 |
| 7 | Bridge contracts, verifiers and keys unknown from the repository | TEL released elsewhere for transfers that never happened | Independent verifiers, delayed administrator: no; not estimated | accounts C.7 |
| 8 | Accounts, validators' execution keys included, are ECDSA-only | Any account that has signed is taken; a validator is pushed out and unstaked | Follow Ethereum (section 10): mostly yes; a Safe or separate delegator as stake owner: no; not estimated | accounts Parts A, B, C.4 |
| 9 | Randomness rests on unique BLS signatures, which ML-DSA cannot replace | Prediction of the shuffle and `PREVRANDAO`; bias too where the attacker can also make leaders miss slots, which forged certificates allow until stage 2 | Hash chain (section 9): yes; not estimated | signatures F.3 to F.6 |
| 10 | Classical node authentication, keys derived from the BLS key | Impersonating nodes on their links | Post-quantum identities: yes; not estimated | inventory C.4, C.5 |
| 11 | Signing not abstracted: 78 to 94 non-test files name a BLS type, depending on the counting method (section 2) | Costlier signature changes | A signing interface returning both: in the first upgrade; M | inventory A6; feasibility A1, A2 item 1 |
| 12 | Documentation the code contradicts | Assumed protection | Correct it: no; not estimated | inventory A9, B9 |

Gaps 1, 2, 8 and 10, and probably 7, open under a classical break of 256-bit curves as well as a quantum computer; gaps 4, 5 and 9 open as well if the break reaches BLS12-381 (section 4).
Every fix that needs an upgrade waits on gap 3, the cheapest of the estimated fixes.

## 7. Next steps for a launched network

Sizes come from the research; none includes an external audit or a testnet rehearsal unless it says so.

**Now, with no network upgrade.**

1. **Name owners:** one for the validator migration, and an emergency group with a channel to operators (section 12, P5); not estimated.
2. **Harden the governance multisig:** a delay guard once tested on the testnet, the bulk of the balance in a timelock vault, separate owners for the twenty validator and reserve Safes, and signing owners replacing their keys in the same batch (accounts C.1, C.2).
   Not estimated; a faulty guard can lock the Safe.
3. **Publish a post-quantum release signature** with every release now, beside the Ed25519 one: an ML-DSA-65 + Ed25519 composite from Sequoia `sq` 1.4, or a stand-alone SLH-DSA signature from OpenSSL 3.5 (accounts C.9; landscape F).
   Require it once a script release ships a verifier that can check it, since GnuPG cannot (section 11); not estimated.
4. **Register validator post-quantum keys:** deploy the separate key contract by ordinary transaction, and have every eligible validator register an ML-DSA-65 key, authorised by its address and a BLS cross-signature, with nodes checking the ML-DSA proof off chain (feasibility B.3).
   Genesis validators register from their Safes, whose owners are the governance owners, so those Safes should get their own owners first (step 2); registration need not wait for the delay guard's trial, and owners alone cannot register a rogue key, because the operator's BLS cross-signature is also required (accounts C.2; feasibility B.3).
   The contract and `keytool` are M each, about 2 to 6 engineer-weeks plus about one auditor-week, with no upgrade; the node read path (L) and keyed-first selection (S to M), 3.5 to 11 more, ship with the first upgrade (feasibility A2, B.7).
   The read path overlaps the first upgrade's item 6 and `keytool` its item 7, so these figures must not simply be added to stage 1's.
   The research's own total, "roughly 7 to 14", does not follow from its table, which sums to 5.5 to 17 on its own scale (feasibility B.7); all of it depends on the library choice (section 8).
5. **Ship a trusted checkpoint:** each release pins a recent epoch-record digest, also published elsewhere, so a forger needs keys of a committee after the pin, not of any past one (inferred from feasibility A3).
   M in its post-upgrade form (feasibility A3 item 13); depends on step 3, because the release joins the chain of trust.
6. **Prepare for emergencies:** write and rehearse the re-key upgrade (feasibility B.6, M) and the account-freeze build (accounts B path 6, not estimated), and confirm the bridge's configuration (accounts C.7).
   Both ship dormant only once a release carries the fork gate, and a post-quantum re-key also needs stage 1's key handling (section 12, Sudden).
7. **Correct the documentation** (inventory A9, B9) and agree the update triggers in section 13.

**The first cryptography upgrade**, stage 1 in feasibility A4, is 13.5 to 24 engineer-weeks of node work, excluding the contract side, library evaluation, audit and rehearsal; it depends on steps 3 and 4 (feasibility A5).
The research's calendar estimate, roughly two to three months for three engineers, is its own inference with no derivation shown; even division gives 4.5 to 8 weeks (feasibility A5).

1. **Mainnet fork gate** (S), shipped dormant in the next ordinary release, so that the machinery is written, tested and in production on mainnet, where it has never run (this report's judgement).
   It is not by itself an emergency path: fork points are compile-time constants, so emergency code must already be in the binary, dormant behind its own gate, for arming to be a change of constants and data (`crates/types/src/forks.rs:940-955`).
   An upgrade is armed at least 8 epochs (two days) ahead, and every node must run the armed build before the epoch preceding it closes; a node on the wrong schedule is caught only when it diverges (feasibility A2).
2. **Hybrid epoch records and consensus results**, the result threshold raised to 7 of 10, with the registered keys pinned as a snapshot in the arming release (feasibility A3, A4).
   This protects all history up to the latest hybrid-signed record, earlier history included by hash, but not live votes.
3. **Activation rule:** registration closes before the arming release is cut, at least 8 epochs before activation, which also meets the three-epoch committee lead (feasibility B.5).
   The arming release waits until every eligible validator's key is registered and checked, and carries keyed-first committee selection; lowering the committee size for a missing key must be scheduled earlier than any governance delay (decision 1; feasibility B.5).
   After activation, epoch votes and consensus-result signatures count only with a valid ML-DSA signature; DAG votes follow from stage 2 (feasibility A4, B.5).
4. **External audit** of the library wrapping, the anchoring rules, the pinned values and the contract, then **a testnet rehearsal** with the upgrade armed (feasibility A5); not estimated.

**Accounts** follow the order in section 10; its one step ahead of Ethereum, a verification precompile after native benchmarks, is M plus audit (feasibility B.7).

**Later.**

1. **Hybrid votes and certificates** (stage 2: 6 to 13 engineer-weeks) once load tests settle certificate transport (section 8).
2. **Not estimated:** the randomness hash chain, which the first upgrade can leave out (section 9; feasibility A2 item 10); post-quantum node identities (feasibility A2 item 11); moving mint authority and fee income (accounts C.1); and retiring BLS only after the seed is replaced, and not while it is unbroken (feasibility A5; signatures Recommendation 3).

## 8. Validator signature schemes

Bytes, not CPU, decide where post-quantum validator signatures can go.
Each cell but the last gives today's BLS figure, then hybrid BLS + ML-DSA-65; the last gives the hybrid's fit, as today's certificate fits both limits (signatures C.5).

| Committee (quorum) | Signature bytes per certificate | Received per validator, KiB/s | Certificate check, ms | Hybrid within 12,000-byte gossip / 1 MiB request limit |
|---|---|---|---|---|
| 10 (7) | 81 / 23,259 | 4.5 / 669.7 | 2.22 / 2.46 | No / yes |
| 25 (17) | 101 / 56,389 | 13.3 / 4,004.3 | 4.69 / 5.25 | No / no |
| 50 (34) | 135 / 112,710 | 31.9 / 15,875.6 | 8.93 / 10.06 | No / no |
| 100 (67) | 202 / 222,040 | 82.9 / 62,275.3 | 16.95 / 19.18 | No / no |

Traffic counts one copy of each certificate, vote and seed signature per 350 ms round; the round time and gossip duplication were not measured, and check times carry about 30 % either way (signatures C.1 to C.5, E.2.2; gossip limit at `crates/config/src/network.rs:593-607`).

Keep BLS alone on votes and certificates for now, and add ML-DSA-65 first to epoch records and consensus results (section 7): on epoch records its signatures cost about 93 kB a day at ten validators, and a hybrid consensus result fits the gossip limit (signatures Recommendation 1, 2; feasibility A2 item 9).
That follows feasibility A4 in moving consensus results early, where signatures Recommendation 1 groups them with votes.
When the DAG itself needs protection, add ML-DSA-65 as a hybrid with three protocol changes: certificates gossiped without their post-quantum signatures, the archive dropping them once checked, and a size rule for vote requests; that works at 10 to 25 validators, not at 100 (signatures Recommendation 1).
SLH-DSA-SHA2-128s, resting on a hash function alone, suits a long-lived root key; stateful hash-based keys (LMS, XMSS) must never serve validators, as a node restored from backup would reuse one-time keys (signatures Recommendation 2, 4).
Keep the hybrid while BLS is unbroken: the BLS half costs 49 bytes a message and guards against a flaw in young ML-DSA code, the Lattice break scenario (signatures Recommendation 3).

Use `aws-lc-rs`, already in the release lockfile (`Cargo.lock:1518-1520`), for its stable ML-DSA API, fastest measured verification (33 µs, on 1.19.0) and a FIPS build option whose ML-DSA approval is not yet confirmed, with `libcrux-ml-dsa` as the second implementation; no Falcon or stateful-scheme crate is ready (signatures E.1).

Ethereum, with a very large validator set, plans hash-based signatures with proof-based aggregation; ten validators can carry each signature individually, at about 7 % more verification work (12 % at 100), once certificates stop carrying them on gossip; volume (about 61 MiB/s per validator at 100) rules it out for large committees (signatures Recommendation 5, C.3, C.5, E.2.4).

## 9. Randomness

The network's only randomness comes from validators' BLS signatures: each proposer signs the epoch, round and previous epoch record's digest in every header, and committed leaders' signatures are folded into a Keccak-256 hash chain (signatures F.1; `crates/types/src/primary/seed_chain.rs:115-124`).
The chain seeds the committee shuffle, `PREVRANDAO` and the order within each round, all active from genesis in mainnet builds (`crates/types/src/forks.rs:283-293,418-428,719-730`).

A leader cannot steer its contribution because a BLS signature is unique: one key and message have exactly one valid signature (`crates/types/src/primary/epoch.rs:286-288`).
ML-DSA, SLH-DSA and FN-DSA signatures are not, so a leader could sign repeatedly and keep the most favourable result, and no verifier could tell (signatures F.3).

An attacker who recovers BLS keys (Sudden) gains prediction from the keys alone: it knows `PREVRANDAO` before a block's transactions are fixed, so it can win contracts that bet on it (signatures F.4).
Bias takes more, namely making leaders miss slots near an epoch's end to steer the shuffle, which forged certificates let it do until votes and certificates are hybrid (signatures F.4; feasibility A4).

Recommended: a per-validator hash chain, committed in advance, each header revealing its round's value in place of the signature; first beside the BLS signature, then alone once BLS is retired (signatures F.5, F.6).
It rests on hashes alone, keeps today's bias exactly, and takes 32 bytes a header beside today's 48 during the transition, then 32 instead of 48 once BLS is retired (signatures F.5).
The first cryptography upgrade can leave the seed as it is (feasibility A2 item 10).

Seven design questions remain open, chiefly where the commitment lives so that a node syncing from epoch records can reach it (signatures F.6).

## 10. Accounts

Every ordinary account is controlled by one secp256k1 ECDSA key, and every transaction, a bundler's included, carries an ECDSA signature (accounts A11).
Mainnet accepts only legacy, EIP-2930 and EIP-1559 transactions, refusing EIP-7702 with no security reason recorded (`crates/tn-reth/src/txn_pool.rs:326-338`; accounts A5, A10).

**What works today, with no upgrade.**
A smart account can check a post-quantum signature in Solidity through the ERC-4337 EntryPoints in genesis, from about 142,000 gas (a limited-use hash-based scheme) to 8.1 million, and about 1.2 million or more for a NIST ML-DSA verifier (about 0.85 million for a non-NIST variant), under the 30-million per-transaction ceiling (accounts A19, A24, B path 1; landscape D.3).
But every verifier is unaudited, shared bundler rules drop validation at or above 500,000 gas, which every ML-DSA verifier found exceeds, and holders must move to a new address.

**What following Ethereum means.**
Ethereum has shipped nothing post-quantum, and its only scheduled account step, EIP-8141 frame transactions, is three Ethereum forks beyond mainnet's Prague rules (landscape D.2; accounts B path 4).
Its December 2029 target is firm only until a January 2027 review (landscape D.1), and three drafts claim precompile address `0x12` (accounts B path 2).

| Step | Needs | Stance | Trigger |
|---|---|---|---|
| Post-quantum ERC-4337 accounts | A bundler; an audited NIST-scheme verifier | Follow | Now for pilots; production after audit |
| EIP-7702 and Osaka, live on Ethereum | Upgrade; a decision on chain-id-0 authorisations | Follow | Next upgrade |
| A verification precompile copying one draft's interface and gas (EIP-8355 preferred) at a provisional address | Upgrade; native benchmarks; a first fork-gated precompile (A17) | Anticipate | After benchmarks; add Ethereum's address once scheduled |
| Frame transactions (EIP-8141) | Glamsterdam and Hegotá rules; a batch-validation design | Follow | Design at Last Call; activate after Ethereum's Hegotá |
| Key deactivation, an `ecrecover` change, then an ECDSA sunset | Ethereum standards (EIP-7851 declined for Hegotá); wallets | Follow; lead only in an emergency | When Ethereum schedules them; sunset last, with years of notice |
| Emergency freeze and recovery | Specification, runbook, wallet tooling | Anticipate: prepare, do not ship | Credible evidence that secp256k1 keys can be derived |

**Why EIP-7702 alone is not protection.**
Delegation keeps the address and adds code, but the original key can still send transactions, re-delegate and sign for contracts that use `ecrecover`, so it protects only together with key deactivation and an `ecrecover` change (accounts B path 3).

**Emergency recovery.**
The freeze-and-prove-seed idea is a 2024 research post, not an EIP; here a freeze can only limit theft, since nothing read supports reverting blocks, and keys not derived from a seed cannot be saved by that method (landscape D.3; accounts B path 6).

## 11. Privileged keys and outside dependencies

Outside consensus, the keys that matter most, in order of consequence, are the governance multisig owners, the release-signing keys, the bridge's verifier and administrator keys, and validators' execution keys: gaps 1, 2, 7 and 8 in section 6, where their fixes are listed (an assessment; accounts C).

**The governance multisig** (`0x…07a0`, three of seven owners, `crates/config/src/node.rs:864-876`) holds 99.915% of supply and also owns the validator registry, so a forged quorum is a consensus compromise too; a delay guard would slow every action, emergencies included (accounts C.1, C.3).

**Release signing** accepts one good signature from an Ed25519 OpenPGP key (`docs/src/maintainers/releasing.md:326`; accounts C.9).
The allowlist at the commit v1.0.0 pins documents two maintainer keys, but the deployment scripts' keyring holds three, unchanged from `scripts-v2.2.0` to their main branch on 3 December 2026 (`6fc25e1`); whether the allowlist has changed since is not verified, so the maintainers should confirm which keys are meant to be trusted.
Post-quantum OpenPGP signatures need new keys, which Sequoia's `sq` 1.4 can make and GnuPG, which the scripts run, cannot verify (section 7, step 3; landscape F; accounts C.9).

**The bridge** appears in the repository only as two code-less genesis accounts of 5,000 TEL each, named as the LayerZero bridge's (`chain-configs/mainnet/accounts.yaml:6-11`); its contracts, keys, verifiers and locked TEL are unknown here, and a loss on the other chain cannot be undone by an upgrade of this one (accounts C.7).

**Harvest now, forge later.**
Public keys recorded today become forgery material once private keys can be computed (accounts C.11).
The release keys, the validators' BLS keys and any key that has signed anything published are already exposed.
Governance owner keys had signed nothing on this chain at genesis, and whether they have signed elsewhere is not known; each multisig action publishes at least three (accounts C.1, C.11).

## 12. Playbooks for the four scenarios

Seven preconditions are missing on mainnet as released:

- **P1**, a way to schedule a mainnet upgrade, armed at least 8 epochs (two days) ahead (gap 3; inventory B4; feasibility A2);
- **P2**, a trusted checkpoint for new nodes (gap 4; inventory A3);
- **P3**, release signing that survives the break (gap 2; accounts C.9);
- **P4**, a delay on the governance multisig (gap 1; accounts C.1);
- **P5**, a decision-maker and a way to reach operators if governance and release keys are suspect, not found in anything read (gap 6; feasibility B.6);
- **P6**, registered post-quantum validator keys and a replacement runbook, of which a sketch exists (gap 5; feasibility B.5, B.6);
- **P7**, an account-freeze build, specified, rehearsed and shipped dormant (gap 8; section 7, step 6; accounts B path 6).

**Warning.**
Before: P1 to P5, the key contract open for registration, and the first cryptography upgrade built and shipped dormant (section 7).
First day: set a key-registration deadline that falls before the arming release is cut, which is at least 8 epochs before activation; the three-epoch committee lead is then met as well (feasibility A2, B.5).
First week: once every eligible validator's key is registered and checked, cut the arming release with the key snapshot pinned and a post-quantum release signature (feasibility A3, B.5; accounts C.9).
Who decides: the project lead, through the normal release process.

**Sudden.**
Every row marked *breaks* in section 3 opens at once, gaps 1, 2 and 4 of section 6 first.
Before: all of P1 to P7, and stage 1 built and shipped dormant; without them nothing is repaired within a week, since replacement keys must be post-quantum and stage 1 alone is 13.5 to 24 engineer-weeks of node work before audit and rehearsal (feasibility A5).
Even with them, a week can protect records, consensus results and accounts, but not live consensus: votes and certificates stay forgeable, so the chain can be halted or its ordering shaped, until stage 2 (6 to 13 engineer-weeks) is live (feasibility A4, A5).
First day: operators start no new node from peers and install nothing whose digest is unconfirmed out of band; running nodes keep their records (inventory A3; accounts C.9).
With P4, forged governance transactions wait in public, and at worst both sides block each other, which buys time for the upgrade (accounts C.1).
First week: arm stage 1 with its key snapshot taken from an out-of-band table, since on-chain registration can itself be forged once addresses and BLS keys break (feasibility A3, B.6), and arm the P7 freeze; both need P1.
The freeze stops every transaction, governance and post-quantum smart accounts included, until a non-ECDSA transaction type exists, because every accepted type is ECDSA-signed (`crates/types/src/lib.rs:86-88`; accounts A5, A11).
It limits theft but cannot be timed to precede it, since theft may be the first sign, and nothing found supports reverting committed blocks (accounts B path 6).
Who decides: nobody is named, and the deciding keys are themselves in doubt.

**Curve break.**
Whether BLS12-381 falls too is unknown (section 4); if it does, this is Sudden.
If it holds, consensus signatures and new-node sync hold (inferred), but accounts, owners who have signed and validators' execution keys do not (accounts C.4).
Even then, exposed governance owner keys reach the committee: the multisig owns the registry, so a forger can eject validators, admit its own and pick the committee within a few epochs, and the same owners control the ten validator Safes (accounts C.2, C.3; `tn-contracts/src/consensus/ConsensusRegistry.sol:357,941,957`).
A forged Ed25519 release signature, with a way to deliver the files, can expose every updating validator's BLS key, also turning this into Sudden (accounts C.9).
Before: P1, P3, P4, P5, P7 and separate owners for the validator Safes.
First day: operators install only releases whose post-quantum signature (P3) verifies or whose digests are confirmed out of band.
First week: the P7 freeze, with the limits given under Sudden.
Who decides: as in Sudden.

**Lattice break.**
Before: validator signatures kept hybrid, as reviewers advise mixing mathematical foundations (landscape B), and P3 built on hash-based SLH-DSA, which RFC 9980 allows (accounts C.9).
First day: no validator signature, release or consensus record is yet forgeable, but accounts that rely on ML-DSA alone are; key registrations and rotations also need the validator's address, which still holds (inferred; feasibility B.6).
First week: move ML-DSA-only accounts, and withdraw any public claim that rests on ML-DSA alone (section 13).
Then plan an upgrade that changes the second signature to a different family, which nothing here sizes, since every estimate assumes ML-DSA-65 (feasibility A5); the BLS half protects consensus meanwhile (section 8).
Who decides: the normal release process, signed with the hash-based key.

## 13. What may be claimed, and when to update the one-pager

The strategy's ladder (strategy section 8) has five rungs, one of them "hybrid consensus from genesis", now passed, and four say "quantum-resistant", a word the public page avoids.

| Stage reached on mainnet | Defensible | Not defensible, and why |
|---|---|---|
| Today | "Not yet post-quantum"; hybrid key exchange on node links, but "node authentication remains classical" (inventory C.6) | "Supports quantum-resistant accounts": every verifier is unaudited (landscape D.3) |
| Post-quantum keys registered | "Every validator has registered a post-quantum key" | That validators sign with them |
| Hybrid epoch records live | "Records up to the latest post-quantum-signed one cannot be rewritten by forging today's signatures", once P3 is enforced, since a release carries the anchor (feasibility A3) | "Post-quantum consensus": live votes stay BLS-only and forgeable (feasibility A4) |
| Hybrid votes and certificates live | "Validators sign every vote with both BLS and a post-quantum scheme" | "Fully post-quantum": randomness and node identities stay classical (feasibility A4) |
| Audited post-quantum accounts available | "New accounts can use audited post-quantum signatures" | "Accounts are post-quantum": existing addresses stay controlled by their ECDSA keys until key deactivation exists (section 10) |
| ECDSA retired | "Validator votes and account signatures are post-quantum", with seed signatures too only once the hash chain replaces them (section 9) | A whole-network claim while outside dependencies stay vulnerable (strategy section 8; accounts C) |

Update the one-pager when:
- a stage above is reached on mainnet;
- the first mainnet upgrade switches on (inventory B8);
- a primary source says what the 2 December disclosures concern, or a public curve attack appears (landscape B);
- the lattice attack moves towards ML-DSA parameters, once validators use ML-DSA (landscape B);
- Ethereum schedules a post-quantum signature precompile, key deactivation or an `ecrecover` change into a fork, Hegotá gets a mainnet date, or the January 2027 review moves the 2029 target (landscape D.1, D.2).

Careful wording names the component, where it is live and what it leaves out, as Hedera does of its account keys: "Neither is quantum-resistant"; QRL's "secure against current and emerging cryptographic threats" claims more than any scheme can (landscape E).
