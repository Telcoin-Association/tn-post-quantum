"""Part C arithmetic: signature bytes, bandwidth, storage, keys and limits.

Usage: python3 -I calc.py > calc-out.md
All byte counts are BCS wire bytes unless a column says "raw".
"""

ROUND_S = 0.35                      # min_header_delay, chain-configs/mainnet/parameters.yaml:5
R = 1 / ROUND_S                     # rounds per second (upper bound)
DAY = 86_400
ROUNDS_DAY = DAY * R
NS = [10, 25, 50, 100]
GOSSIP_MAX = 12_000                 # crates/config/src/network.rs:607
RPC_MAX = 1024 * 1024               # crates/config/src/network.rs:739
SLOT_GAS = 20_000 + 2_100           # EIP-2200 SSTORE_SET_GAS + EIP-2929 COLD_SLOAD_COST
BLS_SIG, BLS_PK = 48, 96
MAX_BATCHES = 10                    # chain-configs/mainnet/parameters.yaml:2

SCHEMES = [
    # name, carries BLS?, PQ signature bytes, PQ public key bytes
    ("BLS only (today)", True, 0, 0),
    ("ML-DSA-44", False, 2420, 1312),
    ("ML-DSA-65", False, 3309, 1952),
    ("Falcon-512", False, 666, 897),
    ("SLH-DSA-128s", False, 7856, 32),
    ("Hybrid BLS + ML-DSA-65", True, 3309, 1952),
    ("Hybrid BLS + ML-DSA-44", True, 2420, 1312),
]


def pre(n):
    """ULEB128 length-prefix bytes for a BCS byte string or sequence of length n."""
    b = 1
    while n >= 128:
        n >>= 7
        b += 1
    return b


def q_of(n):
    return 2 * n // 3 + 1


def field(s):
    return s + pre(s) if s else 0


def bitmap(q):
    raw = 16 + 2 * q                # ran: roaring 0.10.12, see sizes-run.txt
    return raw + pre(raw)


def vote(bls, s):
    return (BLS_SIG + 1 if bls else 0) + field(s)


def cert(n, bls, s):
    """Certificate signature material: state tag + aggregate BLS + PQ vector + bitmap."""
    q = q_of(n)
    pq = (pre(q) + q * field(s)) if s else 0
    return 1 + (BLS_SIG + 1 if bls else 0) + pq + bitmap(q)


def epoch_cert(n, bls, s):
    return cert(n, bls, s) - 1      # no state tag


def header(n):
    """Estimated header bytes with MAX_BATCHES batches and n parents (inferred)."""
    return 142 + 35 * MAX_BATCHES + 33 * n


def kib(b):
    return b / 1024


def mib(b):
    return b / 1024 ** 2


def gib(b):
    return b / 1024 ** 3


def fmt(x):
    return f"{x:,}"


def slots(nbytes):
    if nbytes == 0:
        return 0
    if nbytes <= 31:
        return 1
    return 1 + -(-nbytes // 32)


print("## Per-message signature material (bytes on the wire)\n")
print("| Scheme | Vote | Consensus result | Certificate n=10 (q=7) | n=25 (q=17) | n=50 (q=34) | n=100 (q=67) |")
print("|---|---|---|---|---|---|---|")
for name, bls, s, pk in SCHEMES:
    v = vote(bls, s)
    cells = [f"{fmt(cert(n, bls, s))} ({kib(cert(n, bls, s)):.1f} KiB)" for n in NS]
    print(f"| {name} | {fmt(v)} | {fmt(v)} | " + " | ".join(cells) + " |")

print("\n## Per round and per day\n")
for n in NS:
    q = q_of(n)
    print(f"\n### n = {n}, q = {q}\n")
    print("| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |")
    print("|---|---|---|---|---|---|---|---|")
    for name, bls, s, pk in SCHEMES:
        c = cert(n, bls, s)
        v = vote(bls, s)
        produced = n * c + n * q * v
        recv = (n - 1) * (c + v + BLS_SIG + 1)
        store = n * c * ROUNDS_DAY
        print(
            f"| {name} | {fmt(c)} | {fmt(produced)} ({kib(produced):,.1f} KiB) "
            f"| {fmt(recv)} ({kib(recv):,.1f} KiB) | {kib(recv * R):,.1f} KiB/s | {mib(recv * R * 3600):,.1f} MiB "
            f"| {gib(recv * ROUNDS_DAY):,.2f} GiB | {gib(store):,.2f} GiB |"
        )

print("\n## Epoch certificates per day (4 per day)\n")
print("| Scheme | n=10 | n=25 | n=50 | n=100 |")
print("|---|---|---|---|---|")
for name, bls, s, pk in SCHEMES:
    cells = [f"{fmt(epoch_cert(n, bls, s))} B; {fmt(4 * epoch_cert(n, bls, s))} B/day" for n in NS]
    print(f"| {name} | " + " | ".join(cells) + " |")

print("\n## Public keys\n")
print("| Scheme | Key bytes per validator (raw) | Committee n=10 | n=25 | n=50 | n=100 | Epoch record keys n=100 (2n, wire) | Registry slots | Registry SSTORE gas |")
print("|---|---|---|---|---|---|---|---|---|")
for name, bls, s, pk in SCHEMES:
    per = (BLS_PK if bls else 0) + pk
    rec = 2 * 100 * ((BLS_PK + 1 if bls else 0) + field(pk))
    sl = (slots(BLS_PK) if bls else 0) + slots(pk)
    cells = [fmt(n * per) for n in NS]
    print(f"| {name} | {fmt(per)} | " + " | ".join(cells) + f" | {fmt(rec)} ({kib(rec):,.1f} KiB) | {sl} | {fmt(sl * SLOT_GAS)} |")

print("\n## Limits\n")
print("| Scheme | n | Certificate gossip payload (est.) | vs 12,000 | Vote request with n missing parents | vs 1 MiB | Epoch record + certificate (keys + sigs) | vs 1 MiB |")
print("|---|---|---|---|---|---|---|---|")
for name, bls, s, pk in SCHEMES:
    for n in NS:
        c_full = 1 + header(n) + cert(n, bls, s)
        vote_req = header(n) + pre(n) + n * (header(n) + cert(n, bls, s))
        rec = 2 * n * ((BLS_PK + 1 if bls else 0) + field(pk)) + epoch_cert(n, bls, s) + 200
        print(
            f"| {name} | {n} | {fmt(c_full)} | {'over' if c_full > GOSSIP_MAX else 'fits'} "
            f"| {fmt(vote_req)} | {'over' if vote_req > RPC_MAX else 'fits'} "
            f"| {fmt(rec)} | {'over' if rec > RPC_MAX else 'fits'} |"
        )

print(f"\nrounds per second {R:.4f}, rounds per day {ROUNDS_DAY:,.1f}, slot gas {SLOT_GAS}")
