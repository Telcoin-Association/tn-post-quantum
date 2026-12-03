# Signature benchmark, 3 December 2026

Internal evidence for the sizes, costs and arithmetic in `research/validator-signatures.md`, Parts C and E.

| Path | What it is |
|---|---|
| `Cargo.toml`, `Cargo.lock`, `src/main.rs` | The benchmark: key generation, signing and verification for BLS12-381, ML-DSA, Falcon and SLH-DSA across several Rust libraries, timed call by call. |
| `src/bin/sizes.rs` | Prints the encoded size of a signed vote message and of the signer bitmap at each committee size. |
| `output/bench-run3-pinned.txt`, `output/bench-run5-pinned.txt` | Two of the three pinned single-core runs the note's tables are built from. |
| `output/bench-run2-pinned.txt` | The third pinned run. It signed the same message on every call, so its signing rows are not used. |
| `output/bench-run1.txt` | An early unpinned run with the same flaw; kept for the record, not used. |
| `output/bench-run4-bls-unpinned.txt` | The unpinned BLS run that measures latency with every core available. |
| `output/sizes-run.txt` | Output of `sizes`. |
| `scripts/consolidate.py`, `output/bench-consolidated.md` | Takes the lowest median per operation across the pinned runs and derives the cost of checking a certificate. |
| `scripts/calc.py`, `output/calc-out.md` | The byte, bandwidth, storage and key-size arithmetic of Part C. |

## Reproduce

```
cargo build --release
taskset -c 6 ./target/release/pq-sig-bench
./target/release/pq-sig-bench bls
./target/release/sizes
python3 -I scripts/calc.py
python3 -I scripts/consolidate.py output
```

The host was shared and its clock was not fixed, so single timings carry about 30 % either way.
The ordering between libraries held in every run.
