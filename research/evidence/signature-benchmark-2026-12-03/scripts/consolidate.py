"""Consolidate pinned benchmark runs and derive certificate/round verification costs.

Usage: python3 -I consolidate.py <dir with bench-run*.txt>
Run 2 predates the fresh-digest fix; its ML-DSA and Falcon signing rows carry different op
names, so they never match the final rows and drop out. For each (scheme, library, op) the run
with the lowest median is reported, with that run's p95.
"""
import os
import re
import sys

D = sys.argv[1]
RUNS = {"run2": "bench-run2-pinned.txt", "run3": "bench-run3-pinned.txt", "run5": "bench-run5-pinned.txt"}
row = re.compile(r"^\| (.+?) \| (.+?) \| (.+?) \| (\d+) \| ([\d.]+) \| ([\d.]+) \| (.+?) \| (.+?) \|$")

best = {}
for run, f in RUNS.items():
    for line in open(os.path.join(D, f)):
        m = row.match(line.strip())
        if not m:
            continue
        scheme, lib, op, iters, med, p95 = m.group(1), m.group(2), m.group(3), int(m.group(4)), float(m.group(5)), float(m.group(6))
        key = (scheme, lib, op)
        cur = best.get(key)
        if cur is None or med < cur[1]:
            best[key] = (iters, med, p95, run)

# Keep only keys present in a final run (3 or 5), so run-2-only (flawed) rows are dropped.
final_keys = set()
order = []                          # report in the final run's order
for run in ("run5", "run3"):
    for line in open(os.path.join(D, RUNS[run])):
        m = row.match(line.strip())
        if m:
            key = (m.group(1), m.group(2), m.group(3))
            if key not in final_keys:
                order.append(key)
            final_keys.add(key)

print("| Scheme | Library | Operation | Iterations | Median (µs) | p95 (µs) | Run |")
print("|---|---|---|---|---|---|---|")
for key in order:
    if key not in final_keys:
        continue
    iters, med, p95, run = best[key]
    print(f"| {key[0]} | {key[1]} | {key[2]} | {iters:,} | {med:,.1f} | {p95:,.1f} | {run} |")


def get(scheme, lib, op):
    return best[(scheme, lib, op)][1] / 1000.0  # ms


BLS = ("BLS12-381 min-sig", "blst 0.3.16")
bls_verify = get(*BLS, "verify (sig+pk checks)")
agg = {q: get(*BLS, f"aggregate_verify q={q} (node's call)") for q in (7, 17, 34, 67)}
fast = {q: get(*BLS, f"fast_aggregate_verify q={q} (contrast)") for q in (7, 17, 34, 67)}
pq = {
    "ML-DSA-44 (aws-lc-rs)": get("ML-DSA-44", "aws-lc-rs 1.19.0", "verify (parsed key)"),
    "ML-DSA-65 (aws-lc-rs)": get("ML-DSA-65", "aws-lc-rs 1.19.0", "verify (parsed key)"),
    "ML-DSA-65 (libcrux)": get("ML-DSA-65", "libcrux-ml-dsa 0.0.12 (simd256)", "verify"),
    "ML-DSA-65 (ml-dsa, pure Rust)": get("ML-DSA-65", "ml-dsa 0.1.2", "verify"),
    "Falcon-512 (fn-dsa)": get("Falcon-512", "fn-dsa 0.4.0", "verify"),
    "SLH-DSA-SHA2-128s (fips205)": get("SLH-DSA-SHA2-128s", "fips205 0.5.0", "verify"),
}
print("\nInputs (ms): BLS single verify", round(bls_verify, 4), "agg", {k: round(v, 3) for k, v in agg.items()},
      "fast", {k: round(v, 3) for k, v in fast.items()}, {k: round(v, 4) for k, v in pq.items()})

designs = [("BLS only (today)", True, None)]
for k in pq:
    designs.append((k + " only", False, k))
designs += [("Hybrid BLS + ML-DSA-65 (aws-lc-rs)", True, "ML-DSA-65 (aws-lc-rs)"),
            ("Hybrid BLS + ML-DSA-65 (ml-dsa, pure Rust)", True, "ML-DSA-65 (ml-dsa, pure Rust)"),
            ("Hybrid BLS + ML-DSA-44 (aws-lc-rs)", True, "ML-DSA-44 (aws-lc-rs)")]

NQ = [(10, 7), (25, 17), (50, 34), (100, 67)]
R = 1 / 0.35

print("\n| Design | Certificate q=7 | q=17 | q=34 | q=67 |")
print("|---|---|---|---|---|")
for name, bls, k in designs:
    cells = []
    for n, q in NQ:
        c = (agg[q] if bls else 0) + (q * pq[k] if k else 0)
        cells.append(f"{c:.2f} ms")
    print(f"| {name} | " + " | ".join(cells) + " |")

print("\n| Design | n=10 per round | per second (share of one core) | n=25 | n=50 | n=100 |")
print("|---|---|---|---|---|---|")
for name, bls, k in designs:
    cells = []
    for n, q in NQ:
        one = (bls_verify if bls else 0) + (pq[k] if k else 0)     # one individually signed message
        cert = (agg[q] if bls else 0) + (q * pq[k] if k else 0)
        seed = bls_verify                                          # header seed signature stays BLS
        per_round = (n - 1) * cert + q * one + (n - 1) * seed + (n - 1) / 2 * one
        cells.append((per_round, per_round * R / 1000))
    c10 = cells[0]
    rest = [f"{pr:,.0f} ms; {ps:.2f} cores" for pr, ps in cells[1:]]
    print(f"| {name} | {c10[0]:,.1f} ms | {c10[1]*1000:,.0f} ms/s ({c10[1]*100:.0f} %) | " + " | ".join(rest) + " |")

print("\nContrast: BLS only with fast_aggregate_verify and keys validated once")
for n, q in NQ:
    per_round = (n - 1) * fast[q] + q * bls_verify + (n - 1) * bls_verify + (n - 1) / 2 * bls_verify
    print(f"n={n}: {per_round:,.1f} ms per round, {per_round * R / 1000:.2f} cores")
