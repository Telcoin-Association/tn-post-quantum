Internal. Not for publication.

# The committee shuffle depends on `rand`'s unpinned `StdRng` and sampling helpers

Status: observation, read in the code at v1.0.0; not tested.

## Summary

The next-committee shuffle seeds `rand::rngs::StdRng` with the epoch-close seed and draws from it through `rand`'s own sampling helpers.
The `rand` crate documents `StdRng` as non-portable: a future version may replace its algorithm.
The leader-swap code in the same repository says exactly this and pins `ChaCha12Rng` for that reason, but the committee shuffle was not changed in the same way.
If a later release moved to a `rand` version whose `StdRng` stream or sampling output differs, nodes on the new binary would compute a different committee from nodes on the old one, which is a hypothesis, read from the code and the crate's own documentation, not tested.

## Evidence

All `TN` paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.

| Where | What it shows | How we know |
|---|---|---|
| `crates/tn-reth/src/evm/block.rs:131` | `use rand::{rngs::StdRng, seq::IteratorRandom, Rng as _, SeedableRng as _};` | read |
| `crates/tn-reth/src/evm/block.rs:1555-1571` | `shuffle_new_committee` copies the 32-byte `randomness` into a seed and builds `StdRng::from_seed(seed)` at line 1568, then calls `assemble_new_committee`. | read |
| `crates/tn-reth/src/evm/block.rs:762` | The legacy epoch-close path, kept for re-executing pre-fork testnet history, calls the same `shuffle_new_committee`. | read |
| `crates/tn-reth/src/evm/block.rs:1550-1554` | The doc comment says the seed is "used verbatim as the `StdRng` seed, so every node derives the same RNG stream". | read |
| `crates/tn-reth/src/evm/block.rs:2229-2230` | When too few active validators exist, pending-exit validators are picked with `IteratorRandom::choose_multiple(rng, num_missing)`, a `rand` sampling helper. | read |
| `crates/tn-reth/src/evm/block.rs:2235-2241` | The Fisher-Yates loop draws each index with `rng.random_range(0..=i)`, another `rand` sampling helper. | read |
| `crates/tn-reth/src/evm/block.rs:2245-2249`, `:1531-1534` | The shuffled list is truncated to the committee size and then sorted by address. | read |
| `crates/tn-reth/src/evm/block.rs:101-103` | Module doc: "The RNG draw order inside the shuffle is consensus-critical". | read |
| `crates/tn-reth/src/evm/block.rs:2197-2200` | The draw sequence is "preserved verbatim from the historical implementation, so committees stay byte-identical to the chain's replayed history". | read |
| `crates/consensus/primary/src/consensus/leader_schedule.rs:219-226` | The leader-swap code pins `ChaCha12Rng` and explains why: "`rand` documents `StdRng` as non-portable, reserving the right to replace its algorithm in any release". | read |
| `crates/consensus/primary/src/consensus/leader_schedule.rs:5`, `:228-231` | The leader swap still draws through `rand`'s `IndexedRandom::choose`, so its pin covers the generator but not the sampling helper. | read |
| `Cargo.toml:242-243`; `Cargo.lock:6741-6742` | The workspace asks for `rand = "0.9"` and locks `rand` 0.9.2. `rand` 0.8.5 and 0.10.2 are also in the lock file for other dependencies (`Cargo.lock:6729-6730`, `:6752-6753`). | read |
| `etc/Dockerfile:51` | The release image builds with `cargo build ... --release --locked`, so the lock file, not the manifest range, decides the `rand` version in a release. | read |
| `rand` 0.9.2 crate source, `src/rngs/std.rs:18-24` (local cargo registry) | "Non-portable: any future library version may replace the algorithm and results may be platform-dependent", and it points to `rand_chacha` for a portable generator. Line 14-16 show the current algorithm is `rand_chacha::ChaCha12Rng`. | read |
| `rand` 0.10.2 crate source, `CHANGELOG.md:36` | Version 0.10.0 moved `StdRng` from `rand_chacha` to `chacha20` and states "the output remains the same". | read |
| `rand` 0.10.2 crate source, `CHANGELOG.md:184-196` | The 0.9.0 release lists "Reproducibility-breaking" changes, including a new algorithm for `Uniform` sampling and a change "affecting output of `rand::seq::index::sample` and `rand::seq::SliceRandom::choose_multiple`". | read |
| `crates/tn-reth/src/evm/block.rs:2361-2384` | A unit test pins the committee for seed `[42; 32]` and three active validators to a golden order. | read |
| `crates/consensus/primary/src/consensus/tests/leader_schedule_tests.rs:470-513` | A matching golden test pins the leader-swap selection for five rounds. | read |

Two things follow from reading these together.
First, the generator is not the only moving part: `rand` has changed the output of `random_range` and `choose_multiple` across minor versions before (the 0.9.0 entries above), so pinning `ChaCha12Rng` alone would not freeze the shuffle (inferred).
Second, the golden test at `block.rs:2361-2384` covers the Fisher-Yates path only for a pool of three.
The pending-exit test at `block.rs:2340-2352` checks only the committee's length, and the backfill test at `block.rs:2730-2870` needs every pending-exit validator, so the selection is forced.
A change in `choose_multiple`'s output would therefore not fail any test we found (inferred; we searched `crates/` for callers of `assemble_new_committee` and `shuffle_new_committee`, not every test that might reach them indirectly).

## Hypothesis

If a release moved to a `rand` version whose `StdRng` stream, `random_range` or `choose_multiple` output differs from 0.9.2, the shuffle would pick a different committee from the same seed and the same eligible pool (inferred).
The committee is written into the closing block through `concludeEpoch` calldata (`block.rs:1537-1539`), so the two binaries would disagree on that block's state and execution would fork between them (inferred).
Three situations would expose it.

- A rolling upgrade, where old and new binaries execute the same epoch-closing block.
- A node that re-executes history with the new binary, which would compute different committees for past epochs than the chain recorded.
- A difference between platforms, which the `rand` documentation allows for `StdRng` (`std.rs:22-23`); whether any current target actually differs was not checked.

For any of this to change membership, the eligible pool must exceed the committee size, or the active set must be short and the pending-exit set larger than the gap.
When the pool equals the committee size the shuffle only reorders it and the final sort removes the order (`block.rs:2222-2224`, `:1534`), so the RNG has no effect.
Whether the mainnet pool exceeds the committee size today was not checked.

It would be harmless if every future `rand` upgrade kept `StdRng` on ChaCha12 and kept the sampling algorithms value-stable, or if every upgrade were caught by a test before release.
The 0.10.0 changelog says `StdRng` output did not change in that release, but it also renamed `choose_multiple` to `sample` (`CHANGELOG.md:38`), so that particular bump would not compile without edits to this code, and any edit would be a moment to re-check values (inferred).
The `--locked` release build means the version can only change through a deliberate lock-file update (inferred from `etc/Dockerfile:51`).

## How to investigate

1. Confirm with the maintainers whether the shuffle was left on `StdRng` deliberately, for example to keep pre-fork testnet history re-executable.
   If so, check whether `ChaCha12Rng::from_seed` gives byte-identical draws to `StdRng::from_seed` in `rand` 0.9.2, which `rand` 0.9.2 `src/rngs/std.rs:14-16` suggests.
2. Add golden tests for the shuffle that fail on any change in the draws: a pool larger than the committee (for example 25 eligible, 10 seats), and a short active set filled from a larger pending-exit set so that `choose_multiple` is exercised.
3. Decide whether to own the sampling as well as the generator: a small in-repository Fisher-Yates and index sampler over a pinned ChaCha12 stream would remove the dependence on `rand`'s sampling helpers.
   Any such change must reproduce today's draws exactly, or be introduced behind a fork gate.
4. Apply the same review to the leader swap (`leader_schedule.rs:228-231`), which pins the generator but still uses `rand`'s `choose`.
5. Search the rest of the execution and consensus paths for other seeded `rand` use that feeds consensus state: `grep -rn "from_seed\|seed_from_u64" crates --include=*.rs`, excluding tests.

## Files to start from

- `crates/tn-reth/src/evm/block.rs` (lines 86-103, 1523-1571, 2182-2258, 2299-2384)
- `crates/consensus/primary/src/consensus/leader_schedule.rs` (lines 208-240)
- `crates/consensus/primary/src/consensus/tests/leader_schedule_tests.rs` (lines 470-520)
- `Cargo.toml` (lines 242-243) and `Cargo.lock`
- The `rand` 0.9.2 source: `src/rngs/std.rs`, `src/seq/iterator.rs`, `src/distr/uniform_int.rs`; and `rand`'s `CHANGELOG.md`.

## Reproduction

None yet, because the behaviour only appears across two `rand` versions.
A unit test outline: in a scratch crate, run `assemble_new_committee`'s algorithm (copied verbatim) with `rand` 0.9.2 for a fixed seed and a pool of, say, 25 addresses with 10 seats, record the committee, then repeat with a candidate newer `rand` (adapting renamed functions only) and compare.
The same harness can compare `StdRng` against `rand_chacha::ChaCha12Rng` for equality of draws.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested, and not addressed by that review.
The review's description of the shuffle is in `research/validator-signatures.md`, Part F, section F.1 (table "Where the three users read it") and section F.2.
