Internal. Not for publication.

# Research files

These files are the evidence behind the one-pager and the report.
They were written on 3 December 2026 against telcoin-network at tag `v1.0.0` (commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`, contracts submodule at `8ee062a`).
Code references are `path:line` relative to that repository's root.

| File | What it covers |
|---|---|
| `input-technical-strategy-2026-12.md` | The third-party strategy document, "Post-quantum security for Telcoin Network", exactly as received. |
| `crypto-inventory.md` | What protects what in the released code. Part A consensus, Part B execution, contracts and upgrades, Part C the links between nodes. |
| `hybrid-feasibility.md` | What a hybrid BLS and ML-DSA validator upgrade touches in this code and what it costs. Part A the node, Part B the validator registry, proof of possession and key lifecycle. |
| `validator-signatures.md` | Sizes, bandwidth, storage and CPU cost of each candidate scheme at committees of 10, 25, 50 and 100; a check of the strategy's tables; Rust libraries and a benchmark; Part F on randomness. |
| `accounts-and-dependencies.md` | Where account signatures stand, six paths to post-quantum accounts, and the privileged keys and outside dependencies. |
| `landscape-2026-12.md` | Standards and deadlines, the events of 30 November to 3 December 2026, how far away a quantum break is, Ethereum's plan, other chains, and Rust tooling. |
| `evidence/key-exchange-probe-2026-12-03/` | The probe that shows two v1.0.0 nodes negotiate the hybrid key exchange, with its output. |
| `evidence/signature-benchmark-2026-12-03/` | The signature benchmark crate, its lockfile, every run's output and the arithmetic scripts. |

## How each statement is marked

Every factual statement says how it is known.
**Read** means the cited lines were opened.
**Ran** means something was executed and its output seen.
**Source** means an external page was opened, and the entry gives its URL, its own date and the date it was opened.
**Inferred** means reasoning from the above.
**Not verified** means it was not checked; each file ends with a list of these.

Nothing here was tested on the running network.
Mainnet block production was not observed from the host this was written on (`crypto-inventory.md`, section B7).
The text of the NSA advisory of 2 December 2026 could not be opened and is known only through press coverage (`landscape-2026-12.md`, Part B).

## Where the files disagree, and which to follow

The files were written in parallel, so a few points are stated differently in two places.
The report follows the right-hand column.

| Point | One file says | Another says | Follow |
|---|---|---|---|
| Where EIP-7702 and blob transactions are refused | `accounts-and-dependencies.md`, table A1: four points, counting RPC forwarding | `crypto-inventory.md`, B2 and B9: three checks that every node runs (pool, batch builder, batch validator) and two optional screens | The inventory: three plus two optional. The fourth point in the accounts file is one of the optional screens. |
| Whether a post-quantum proof of possession needs a new precompile | `validator-signatures.md`, C.4: yes | `hybrid-feasibility.md`, B.3: no, nodes can check it off chain while the validator's address and BLS key authorise the registration on chain | The feasibility file. A precompile is needed only when a contract must verify the signature itself. |
| How many files name a BLS type | `crypto-inventory.md`, A6: 94 files, 1,621 occurrences | `hybrid-feasibility.md`, A1: 78 files, 1,183 occurrences | Both are right for their method. The inventory drops test paths but counts files with in-file test modules whole; the feasibility file also drops everything after a top-level test module, `test-utils` crates and benches. With tests included the count is 138 files and 1,895 occurrences. |
| Size of a hybrid certificate at ten validators | `hybrid-feasibility.md`, A2: about 24 KB | `validator-signatures.md`, C.2: 23,259 bytes | The signatures file for the exact figure: it counts signatures, the signer bitmap and framing on the wire. The feasibility figure adds an estimated header. |
| Gas for a Solidity post-quantum verifier | `landscape-2026-12.md`, Part D: about 0.5 to 8 million | `accounts-and-dependencies.md`, Part B path 1: 94,000 to 8.1 million | The accounts file: its lower figure is a hash-based verifier the landscape range leaves out. All figures are the authors' own. |
| Whether a post-quantum smart account can use EIP-7702 delegation | `landscape-2026-12.md`, Part D: yes, on any EVM chain | `accounts-and-dependencies.md`, Part A: this network refuses EIP-7702 transactions | The accounts file, for this network. |
| Whether Sequoia can make OpenPGP post-quantum signatures | `accounts-and-dependencies.md`, Part C: not verified | `landscape-2026-12.md`, Part F: `sq` 1.4.0 can, from the primary source | The landscape file. |
| Whether the node's transport negotiates the hybrid key exchange | `validator-signatures.md`, D.3: not checked there | `crypto-inventory.md`, C.3: confirmed by a run on the v1.0.0 library versions | The inventory. |
| Lead time for an upgrade | `hybrid-feasibility.md`, A2 and A5: arm at least eight epochs ahead | `hybrid-feasibility.md`, B.5: key registration closes at least three epochs before activation | Both hold; they are separate rules. The first is how far ahead the release that sets the epoch must be out. The second is there so that the committee chosen for the activation epoch can be checked against the registered keys. |

## Corrections to the planning notes

Each file records where it found the notes it started from to be wrong.
The three that changed the plan are these.
The strategy's "at genesis" has passed, so every such step is now an upgrade to a launched network (`hybrid-feasibility.md`, A3 and A6).
Validators can register post-quantum keys through a separate contract, with no new precompile and no change to the registry's code (`hybrid-feasibility.md`, B.3).
Mainnet builds contain no way to schedule an upgrade or swap a contract's code; that machinery is compiled into testnet builds only (`crypto-inventory.md`, B4; `hybrid-feasibility.md`, B.4).
