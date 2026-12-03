# Input: "Post-quantum security for Telcoin Network", technical strategy, December 2026

**Internal. Not written in this repository.**
This is the third-party strategy document handed to this review on 3 December 2026, kept exactly as received so the report's claim-by-claim assessment has a fixed text to refer to.
It is a text export of a six-page PDF: tables are flattened to lines, and the page footers ("TELCOIN NETWORK / POST-QUANTUM SECURITY n") run into the following text where the export joined them.
Nothing below this line has been edited, so the one-sentence-per-line convention of this repository does not apply to it.
Its claims are assessed in [`report/post-quantum-plan-review.md`](../report/post-quantum-plan-review.md); several are wrong for the launched network, so do not quote from it without reading that assessment.

```text
Post-quantum security for Telcoin Network
Technical strategy | December 2026
Telcoin Network has a significant advantage over Ethereum: it has an opportunity to introduce post-quantum
cryptography before accumulating years of legacy accounts, validator keys, smart contracts and financial
assets. Rather than following Ethereum’s multiyear migration roadmap, Telcoin could design quantum
resistance into its protocol from inception.
• Make the underlying consensus and settlement infrastructure quantum-resistant from launch.
• Preserve EVM compatibility while introducing quantum-resistant accounts and a path to eventually eliminate
dependence on ECDSA.
The second objective is particularly important because Telcoin’s positioning as financial infrastructure for
regulated banks and telecommunications operators makes long-term settlement security a strategic
differentiator.
1. Telcoin’s architecture is particularly well suited to this
The published architecture, GitHub repository and mainnet roadmap describe the following components:
• Narwhal for its DAG-based mempool.
• Bullshark for Byzantine fault-tolerant consensus.
• Reth for Ethereum-compatible execution.
• BLS signatures for validator authentication and consensus certificates.
• A defined population of eligible mobile network operators as validators.
Most importantly, Telcoin’s consensus layer is independent of its execution layer. This means its consensus
cryptography can be changed without fundamentally altering the EVM. This potentially makes Telcoin’s
transition substantially simpler than Ethereum’s.
2. Introduce hybrid validator signatures at genesis
Rather than immediately replacing BLS, introduce a hybrid BLS + ML-DSA signature architecture. ML-DSA
(formerly Dilithium) is a NIST-standardized post-quantum digital signature algorithm under FIPS 204.
Every validator would generate two independent sets of keys: a conventional BLS key pair and a post-quantum
ML-DSA-65 key pair. A consensus certificate would only be valid if both signature requirements were satisfied
by the required validator quorum.
Proposed architecture Function
MNO validators Independent BLS and ML-DSA keys
Narwhal / Bullshark Existing DAG consensus architecture
BLS + ML-DSA verification Both required for quorum certificate
Reth / EVM Execution layer
TELCOIN NETWORK / POST-QUANTUM SECURITY 1The hybrid approach has an additional benefit: even if a vulnerability is subsequently discovered in ML-DSA,
conventional BLS security remains in place against classical attackers.
Why Telcoin could do this before Ethereum
Ethereum has an enormous validator population, which makes efficient signature aggregation essential. Telcoin
has a more manageable validator population consisting of telecommunications operators. Consequently, it
could potentially use individual post-quantum signatures in consensus certificates without waiting for the
sophisticated aggregation technology Ethereum is developing.
Property BLS ML-DSA-44 ML-DSA-65 ML-DSA-87
Public key 48 B 1,312 B 1,952 B 2,592 B
Signature 96 B 2,420 B 3,309 B 4,627 B
NIST PQ category — 2 3 5
Quantum-resistant No Yes Yes Yes
Initially evaluate ML-DSA-65 as a balance between security and performance.
Bandwidth overhead — illustrative equal-weight validator committee. Quorum = floor(2n/3) + 1. Hybrid
signature payload = 96 bytes + quorum × individual PQ signature size.
Validators Quorum Hybrid ML-DSA-65 payload Size (KiB)
10 7 23,259 bytes 22.7
25 17 56,349 bytes 55.0
50 34 112,602 bytes 110.0
100 67 221,799 bytes 216.6
With 10 validators, the additional signature payload would be approximately 23 KB per certificate. This excludes
signer metadata, certificate headers, retransmission and other protocol overhead. Narwhal produces numerous
certificates, so the relevant performance metric is total certificate throughput, verification cost and storage
growth rather than simply the size of an individual certificate.
3. Protect the entire chain of trust from genesis
According to its documentation, Telcoin Network maintains three interconnected chains:
Chain Function
Consensus chain Canonical transaction ordering
Execution chain EVM transactions and resulting state
Epoch chain Validator committee membership and state checkpoints
TELCOIN NETWORK / POST-QUANTUM SECURITY 2Currently, BLS signatures are integral to certificate verification, epoch transitions, randomness generation and
trustless synchronization. Introducing ML-DSA would need to extend beyond ordinary validator votes.
Component Required modification
Consensus certificates Require post-quantum quorum signatures
Epoch certificates Require post-quantum authorization
Validator registry Register independent PQ public keys
Proof of possession Support PQ key ownership verification
Committee selection Review BLS-dependent randomness
Node synchronization Verify PQ certificates back to genesis
Validator key rotation Require PQ authorization
Peer authentication Introduce hybrid authentication
Doing this at genesis is particularly valuable because future nodes would be able to verify the entire
blockchain’s history using quantum-resistant authentication, rather than relying on historical checkpoints
secured exclusively by vulnerable cryptography.
4. Add native post-quantum verification to the EVM
Telcoin could introduce an ML-DSA verification precompile into its Reth-based execution environment. A
precompile is a native cryptographic function that smart contracts can invoke without performing all the
underlying computations in Solidity.
• Quantum-resistant consumer wallets and bank custody accounts.
• Quantum-resistant stablecoin minting and burning authorization.
• Quantum-resistant multisignature treasury accounts and smart contract administration.
Proposed smart account Function
Permanent EVM address Balances, stablecoins and financial positions
Programmable authentication P-256 passkeys; ECDSA compatibility; ML-DSA post-quantum signatures
Authentication policies can evolve without changing the account address. For quantum resistance, classical
authentication alone must not be sufficient to authorize transactions or change the policy.
ERC-4337 could provide an initial implementation path without requiring a completely new native transaction
format. Longer term, Telcoin could introduce native account abstraction or a dedicated post-quantum
transaction type. None of this requires abandoning Solidity, ERC-20, Uniswap or general EVM smart contract
compatibility.
TELCOIN NETWORK / POST-QUANTUM SECURITY 35. Upgrade network communications
Telcoin could introduce hybrid ML-KEM-768 key establishment for encrypted communications between nodes.
ML-KEM (formerly Kyber) is standardized under NIST FIPS 203.
Function Proposed cryptography
Network session key establishment X25519 + ML-KEM-768
Node identity authentication Classical signatures + ML-DSA
Symmetric encryption AES-256-GCM or ChaCha20-Poly1305
Validator key storage PQ-capable secure hardware where available
Software release authentication Classical + PQ signatures
This would also address the risk of encrypted network communications being captured today and decrypted by
future quantum computers.
NIST standards: FIPS 203 — ML-KEM and FIPS 204 — ML-DSA.
6. Telcoin may be able to avoid some of Ethereum’s problems
entirely
Challenge Ethereum Telcoin Network
Existing legacy wallets Enormous population Limited initial population
Validator coordination Highly distributed Identifiable MNO operators
PQ signature aggregation Major engineering dependency Potentially avoidable initially
Historical chain migration Required Avoidable if implemented at genesis
Consensus architecture Ethereum-specific PoS Independent DAG-based BFT
KZG blob commitments Must migrate Potentially unnecessary for native
settlement
Banking account migration Existing ecosystem Can establish new standards from
inception
Telcoin would still need to address quantum vulnerabilities in any inherited EVM features, bridges and external
proof systems it actually uses. A bridge to Ethereum cannot provide fully quantum-resistant cross-chain asset
security if Ethereum itself remains vulnerable. Native stablecoins issued directly on Telcoin Network could avoid
that particular dependency.
7. What to prioritize before mainnet launch
Telcoin’s published roadmap lists a cryptographic security assessment among its remaining mainnet readiness
steps. This makes the timing particularly relevant.
TELCOIN NETWORK / POST-QUANTUM SECURITY 4Priority Development work Relative complexity
P0 PQ validator key registration and genesis configuration Medium
P0 Hybrid consensus and epoch certificates High
P0 PQ-secured validator registry and governance Medium–high
P0 Independent cryptographic and consensus security audit High
P1 ML-DSA EVM precompile Medium
P1 Quantum-resistant smart account standard Medium
P1 PQ treasury and stablecoin administration Medium
P1 Hybrid encrypted validator communications Medium–high
P2 Efficient PQ signature aggregation High
P2 Native PQ transaction types High
P2 Wider ecosystem and bridge migration High
These are preliminary engineering complexity estimates, not estimates based on an internal code review.
Commission a focused feasibility assessment covering the Rust cryptographic libraries, consensus certificate
formats, validator registry, epoch synchronization and realistic performance benchmarks before deciding
whether to make hybrid consensus a mainnet launch requirement.
8. What Telcoin could legitimately claim
There are several levels of quantum resistance, and the distinction matters particularly when marketing to
regulated financial institutions.
Implementation Defensible positioning
PQ verification precompile Supports post-quantum cryptography
PQ smart accounts Supports quantum-resistant accounts
Hybrid consensus from genesis Quantum-resistant consensus and settlement
Hybrid consensus, PQ accounts and
secured critical infrastructure
Quantum-resistant native financial infrastructure
All of the above, but legacy ECDSA
accounts remain
Quantum-resistant infrastructure with legacy compatibility
Avoid claiming that the entire network is quantum-proof as long as conventional accounts and external
dependencies remain vulnerable.
TELCOIN NETWORK / POST-QUANTUM SECURITY 5Recommendation
The most compelling opportunity is to establish quantum-resistant consensus from genesis while
maintaining Ethereum execution compatibility.
Telcoin could subsequently develop quantum-resistant banking accounts, stablecoins and institutional custody
independently of Ethereum’s upgrade schedule. For Telcoin’s banking strategy, this could be a meaningful
competitive advantage. Banks are accustomed to thinking about infrastructure lifecycles measured in decades
rather than years, and post-quantum migration is increasingly relevant to their technology procurement.
Strategic positioning: An EVM-compatible, post-quantum-secured financial settlement network operated by
the world’s telecommunications operators.
Seriously investigate whether hybrid validator signatures can be implemented before mainnet. Unlike most
other enhancements, this is an opportunity whose value is substantially greater before genesis than afterward.
Source references: Telcoin Association GitHub; Telcoin Network; NIST FIPS 203 and 204 (linked above).
Original chat citation links were not available for direct export. Proposed designs are not descriptions of
deployed functionality.
TELCOIN NETWORK / POST-QUANTUM SECURITY 6
```
