| Scheme | Library | Operation | Iterations | Median (µs) | p95 (µs) | Run |
|---|---|---|---|---|---|---|
| BLS12-381 min-sig | blst 0.3.16 | keygen | 2,000 | 148.6 | 153.8 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | sign | 2,000 | 118.6 | 149.2 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | verify (sig+pk checks) | 2,000 | 848.2 | 900.0 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | decode 48-byte signature | 2,000 | 10.0 | 10.1 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 7 signatures | 1,000 | 240.2 | 269.3 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=7 (node's call) | 1,000 | 2,222.9 | 2,564.8 | run3 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=7 (contrast) | 1,000 | 815.0 | 881.9 | run3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 17 signatures | 1,000 | 583.6 | 641.7 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=17 (node's call) | 1,000 | 4,686.4 | 4,962.6 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=17 (contrast) | 1,000 | 826.2 | 877.1 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 34 signatures | 1,000 | 1,169.3 | 1,336.8 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=34 (node's call) | 500 | 8,933.1 | 22,696.2 | run2 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=34 (contrast) | 500 | 845.3 | 895.2 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 67 signatures | 1,000 | 2,306.2 | 2,456.9 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=67 (node's call) | 500 | 16,951.6 | 23,128.8 | run5 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=67 (contrast) | 500 | 876.3 | 936.2 | run5 |
| ML-DSA-44 | ml-dsa 0.1.2 | keygen | 1,000 | 158.9 | 195.1 | run5 |
| ML-DSA-44 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 352.3 | 1,283.7 | run3 |
| ML-DSA-44 | ml-dsa 0.1.2 | verify | 2,000 | 58.9 | 61.8 | run3 |
| ML-DSA-65 | ml-dsa 0.1.2 | keygen | 1,000 | 253.6 | 298.7 | run5 |
| ML-DSA-65 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 627.6 | 2,233.8 | run5 |
| ML-DSA-65 | ml-dsa 0.1.2 | verify | 2,000 | 80.7 | 93.8 | run5 |
| ML-DSA-87 | ml-dsa 0.1.2 | keygen | 1,000 | 391.9 | 444.3 | run5 |
| ML-DSA-87 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 693.7 | 2,212.2 | run5 |
| ML-DSA-87 | ml-dsa 0.1.2 | verify | 2,000 | 120.7 | 135.7 | run2 |
| ML-DSA-44 | fips204 0.5.0 | keygen | 1,000 | 102.5 | 126.6 | run5 |
| ML-DSA-44 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 226.3 | 727.3 | run3 |
| ML-DSA-44 | fips204 0.5.0 | verify | 2,000 | 72.6 | 97.7 | run5 |
| ML-DSA-65 | fips204 0.5.0 | keygen | 1,000 | 175.5 | 180.9 | run3 |
| ML-DSA-65 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 394.2 | 1,106.1 | run5 |
| ML-DSA-65 | fips204 0.5.0 | verify | 2,000 | 121.5 | 124.0 | run3 |
| ML-DSA-87 | fips204 0.5.0 | keygen | 1,000 | 273.4 | 320.7 | run3 |
| ML-DSA-87 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 486.4 | 1,271.0 | run3 |
| ML-DSA-87 | fips204 0.5.0 | verify | 2,000 | 207.9 | 214.1 | run5 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 28.7 | 30.6 | run2 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 65.5 | 190.9 | run3 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 31.6 | 32.5 | run3 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 52.8 | 54.5 | run2 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 114.6 | 305.1 | run3 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 52.0 | 57.7 | run3 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 84.7 | 99.7 | run2 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 154.2 | 365.2 | run3 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 85.6 | 88.1 | run3 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | keygen | 1,000 | 26.1 | 28.2 | run5 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 64.2 | 186.7 | run5 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 20.3 | 20.8 | run3 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | keygen | 1,000 | 42.2 | 44.2 | run5 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 96.9 | 290.2 | run5 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 33.2 | 33.8 | run3 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | keygen | 1,000 | 61.0 | 91.2 | run5 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 124.7 | 320.6 | run5 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 50.9 | 52.8 | run3 |
| Falcon-512 | fn-dsa 0.4.0 | keygen | 200 | 1,771.6 | 3,169.0 | run3 |
| Falcon-512 | fn-dsa 0.4.0 | sign (fresh digest per call) | 2,000 | 185.3 | 228.7 | run5 |
| Falcon-512 | fn-dsa 0.4.0 | verify | 2,000 | 9.5 | 9.6 | run5 |
| Falcon-1024 | fn-dsa 0.4.0 | keygen | 50 | 7,573.7 | 19,781.3 | run5 |
| Falcon-1024 | fn-dsa 0.4.0 | sign (fresh digest per call) | 2,000 | 369.1 | 421.8 | run5 |
| Falcon-1024 | fn-dsa 0.4.0 | verify | 2,000 | 18.0 | 18.2 | run5 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | keygen | 20 | 135,988.4 | 137,308.5 | run5 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | sign (hedged) | 20 | 1,039,505.0 | 1,191,670.2 | run5 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | verify | 500 | 1,078.5 | 1,151.6 | run3 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | keygen | 20 | 216,262.3 | 219,672.9 | run3 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | sign (hedged) | 20 | 1,653,475.2 | 3,510,542.7 | run5 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | verify | 500 | 1,496.5 | 1,596.3 | run2 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | keygen | 200 | 2,100.5 | 2,235.1 | run5 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | sign (hedged) | 100 | 49,976.6 | 51,364.8 | run5 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | verify | 500 | 2,832.1 | 3,003.0 | run3 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | keygen | 200 | 3,340.1 | 3,535.5 | run3 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | sign (hedged) | 100 | 79,989.1 | 82,748.9 | run5 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | verify | 500 | 4,591.5 | 4,870.4 | run3 |

Inputs (ms): BLS single verify 0.8482 agg {7: 2.223, 17: 4.686, 34: 8.933, 67: 16.952} fast {7: 0.815, 17: 0.826, 34: 0.845, 67: 0.876} {'ML-DSA-44 (aws-lc-rs)': 0.0203, 'ML-DSA-65 (aws-lc-rs)': 0.0332, 'ML-DSA-65 (libcrux)': 0.052, 'ML-DSA-65 (ml-dsa, pure Rust)': 0.0807, 'Falcon-512 (fn-dsa)': 0.0095, 'SLH-DSA-SHA2-128s (fips205)': 1.0785}

| Design | Certificate q=7 | q=17 | q=34 | q=67 |
|---|---|---|---|---|
| BLS only (today) | 2.22 ms | 4.69 ms | 8.93 ms | 16.95 ms |
| ML-DSA-44 (aws-lc-rs) only | 0.14 ms | 0.35 ms | 0.69 ms | 1.36 ms |
| ML-DSA-65 (aws-lc-rs) only | 0.23 ms | 0.56 ms | 1.13 ms | 2.22 ms |
| ML-DSA-65 (libcrux) only | 0.36 ms | 0.88 ms | 1.77 ms | 3.48 ms |
| ML-DSA-65 (ml-dsa, pure Rust) only | 0.56 ms | 1.37 ms | 2.74 ms | 5.41 ms |
| Falcon-512 (fn-dsa) only | 0.07 ms | 0.16 ms | 0.32 ms | 0.64 ms |
| SLH-DSA-SHA2-128s (fips205) only | 7.55 ms | 18.33 ms | 36.67 ms | 72.26 ms |
| Hybrid BLS + ML-DSA-65 (aws-lc-rs) | 2.46 ms | 5.25 ms | 10.06 ms | 19.18 ms |
| Hybrid BLS + ML-DSA-65 (ml-dsa, pure Rust) | 2.79 ms | 6.06 ms | 11.68 ms | 22.36 ms |
| Hybrid BLS + ML-DSA-44 (aws-lc-rs) | 2.37 ms | 5.03 ms | 9.62 ms | 18.31 ms |

| Design | n=10 per round | per second (share of one core) | n=25 | n=50 | n=100 |
|---|---|---|---|---|---|
| BLS only (today) | 37.4 ms | 107 ms/s (11 %) | 157 ms; 0.45 cores | 529 ms; 1.51 cores | 1,861 ms; 5.32 cores |
| ML-DSA-44 (aws-lc-rs) only | 9.1 ms | 26 ms/s (3 %) | 29 ms; 0.08 cores | 77 ms; 0.22 cores | 221 ms; 0.63 cores |
| ML-DSA-65 (aws-lc-rs) only | 10.1 ms | 29 ms/s (3 %) | 35 ms; 0.10 cores | 99 ms; 0.28 cores | 308 ms; 0.88 cores |
| ML-DSA-65 (libcrux) only | 11.5 ms | 33 ms/s (3 %) | 43 ms; 0.12 cores | 131 ms; 0.37 cores | 435 ms; 1.24 cores |
| ML-DSA-65 (ml-dsa, pure Rust) only | 13.6 ms | 39 ms/s (4 %) | 56 ms; 0.16 cores | 181 ms; 0.52 cores | 629 ms; 1.80 cores |
| Falcon-512 (fn-dsa) only | 8.3 ms | 24 ms/s (2 %) | 25 ms; 0.07 cores | 58 ms; 0.17 cores | 148 ms; 0.42 cores |
| SLH-DSA-SHA2-128s (fips205) only | 88.0 ms | 251 ms/s (25 %) | 492 ms; 1.40 cores | 1,901 ms; 5.43 cores | 7,363 ms; 21.04 cores |
| Hybrid BLS + ML-DSA-65 (aws-lc-rs) | 39.9 ms | 114 ms/s (11 %) | 172 ms; 0.49 cores | 586 ms; 1.67 cores | 2,085 ms; 5.96 cores |
| Hybrid BLS + ML-DSA-65 (ml-dsa, pure Rust) | 43.4 ms | 124 ms/s (12 %) | 193 ms; 0.55 cores | 668 ms; 1.91 cores | 2,406 ms; 6.87 cores |
| Hybrid BLS + ML-DSA-44 (aws-lc-rs) | 38.9 ms | 111 ms/s (11 %) | 166 ms; 0.48 cores | 564 ms; 1.61 cores | 1,998 ms; 5.71 cores |

Contrast: BLS only with fast_aggregate_verify and keys validated once
n=10: 24.7 ms per round, 0.07 cores
n=25: 64.8 ms per round, 0.19 cores
n=50: 132.6 ms per round, 0.38 cores
n=100: 269.5 ms per round, 0.77 cores
