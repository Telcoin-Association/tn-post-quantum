## Per-message signature material (bytes on the wire)

| Scheme | Vote | Consensus result | Certificate n=10 (q=7) | n=25 (q=17) | n=50 (q=34) | n=100 (q=67) |
|---|---|---|---|---|---|---|
| BLS only (today) | 49 | 49 | 81 (0.1 KiB) | 101 (0.1 KiB) | 135 (0.1 KiB) | 202 (0.2 KiB) |
| ML-DSA-44 | 2,422 | 2,422 | 16,987 (16.6 KiB) | 41,227 (40.3 KiB) | 82,435 (80.5 KiB) | 162,428 (158.6 KiB) |
| ML-DSA-65 | 3,311 | 3,311 | 23,210 (22.7 KiB) | 56,340 (55.0 KiB) | 112,661 (110.0 KiB) | 221,991 (216.8 KiB) |
| Falcon-512 | 668 | 668 | 4,709 (4.6 KiB) | 11,409 (11.1 KiB) | 22,799 (22.3 KiB) | 44,910 (43.9 KiB) |
| SLH-DSA-128s | 7,858 | 7,858 | 55,039 (53.7 KiB) | 133,639 (130.5 KiB) | 267,259 (261.0 KiB) | 526,640 (514.3 KiB) |
| Hybrid BLS + ML-DSA-65 | 3,360 | 3,360 | 23,259 (22.7 KiB) | 56,389 (55.1 KiB) | 112,710 (110.1 KiB) | 222,040 (216.8 KiB) |
| Hybrid BLS + ML-DSA-44 | 2,471 | 2,471 | 17,036 (16.6 KiB) | 41,276 (40.3 KiB) | 82,484 (80.6 KiB) | 162,477 (158.7 KiB) |

## Per round and per day


### n = 10, q = 7

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 81 | 4,240 (4.1 KiB) | 1,611 (1.6 KiB) | 4.5 KiB/s | 15.8 MiB | 0.37 GiB | 0.19 GiB |
| ML-DSA-44 | 16,987 | 339,410 (331.5 KiB) | 175,122 (171.0 KiB) | 488.6 KiB/s | 1,717.8 MiB | 40.26 GiB | 39.05 GiB |
| ML-DSA-65 | 23,210 | 463,870 (453.0 KiB) | 239,130 (233.5 KiB) | 667.2 KiB/s | 2,345.7 MiB | 54.98 GiB | 53.36 GiB |
| Falcon-512 | 4,709 | 93,850 (91.7 KiB) | 48,834 (47.7 KiB) | 136.3 KiB/s | 479.0 MiB | 11.23 GiB | 10.83 GiB |
| SLH-DSA-128s | 55,039 | 1,100,450 (1,074.7 KiB) | 566,514 (553.2 KiB) | 1,580.7 KiB/s | 5,557.1 MiB | 130.24 GiB | 126.54 GiB |
| Hybrid BLS + ML-DSA-65 | 23,259 | 467,790 (456.8 KiB) | 240,012 (234.4 KiB) | 669.7 KiB/s | 2,354.3 MiB | 55.18 GiB | 53.47 GiB |
| Hybrid BLS + ML-DSA-44 | 17,036 | 343,330 (335.3 KiB) | 176,004 (171.9 KiB) | 491.1 KiB/s | 1,726.5 MiB | 40.46 GiB | 39.17 GiB |

### n = 25, q = 17

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 101 | 23,350 (22.8 KiB) | 4,776 (4.7 KiB) | 13.3 KiB/s | 46.8 MiB | 1.10 GiB | 0.58 GiB |
| ML-DSA-44 | 41,227 | 2,060,025 (2,011.7 KiB) | 1,048,752 (1,024.2 KiB) | 2,926.2 KiB/s | 10,287.4 MiB | 241.11 GiB | 236.96 GiB |
| ML-DSA-65 | 56,340 | 2,815,675 (2,749.7 KiB) | 1,432,800 (1,399.2 KiB) | 3,997.8 KiB/s | 14,054.7 MiB | 329.41 GiB | 323.82 GiB |
| Falcon-512 | 11,409 | 569,125 (555.8 KiB) | 291,024 (284.2 KiB) | 812.0 KiB/s | 2,854.7 MiB | 66.91 GiB | 65.57 GiB |
| SLH-DSA-128s | 133,639 | 6,680,625 (6,524.0 KiB) | 3,397,104 (3,317.5 KiB) | 9,478.5 KiB/s | 33,322.9 MiB | 781.01 GiB | 768.10 GiB |
| Hybrid BLS + ML-DSA-65 | 56,389 | 2,837,725 (2,771.2 KiB) | 1,435,152 (1,401.5 KiB) | 4,004.3 KiB/s | 14,077.7 MiB | 329.95 GiB | 324.10 GiB |
| Hybrid BLS + ML-DSA-44 | 41,276 | 2,082,075 (2,033.3 KiB) | 1,051,104 (1,026.5 KiB) | 2,932.8 KiB/s | 10,310.5 MiB | 241.65 GiB | 237.24 GiB |

### n = 50, q = 34

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 135 | 90,050 (87.9 KiB) | 11,417 (11.1 KiB) | 31.9 KiB/s | 112.0 MiB | 2.62 GiB | 1.55 GiB |
| ML-DSA-44 | 82,435 | 8,239,150 (8,046.0 KiB) | 4,160,394 (4,062.9 KiB) | 11,608.2 KiB/s | 40,810.2 MiB | 956.49 GiB | 947.61 GiB |
| ML-DSA-65 | 112,661 | 11,261,750 (10,997.8 KiB) | 5,685,029 (5,551.8 KiB) | 15,862.2 KiB/s | 55,765.7 MiB | 1,307.01 GiB | 1,295.06 GiB |
| Falcon-512 | 22,799 | 2,275,550 (2,222.2 KiB) | 1,152,284 (1,125.3 KiB) | 3,215.1 KiB/s | 11,303.0 MiB | 264.91 GiB | 262.08 GiB |
| SLH-DSA-128s | 267,259 | 26,721,550 (26,095.3 KiB) | 13,483,134 (13,167.1 KiB) | 37,620.4 KiB/s | 132,259.0 MiB | 3,099.82 GiB | 3,072.19 GiB |
| Hybrid BLS + ML-DSA-65 | 112,710 | 11,347,500 (11,081.5 KiB) | 5,689,831 (5,556.5 KiB) | 15,875.6 KiB/s | 55,812.8 MiB | 1,308.11 GiB | 1,295.62 GiB |
| Hybrid BLS + ML-DSA-44 | 82,484 | 8,324,900 (8,129.8 KiB) | 4,165,196 (4,067.6 KiB) | 11,621.6 KiB/s | 40,857.3 MiB | 957.59 GiB | 948.17 GiB |

### n = 100, q = 67

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 202 | 348,500 (340.3 KiB) | 29,700 (29.0 KiB) | 82.9 KiB/s | 291.3 MiB | 6.83 GiB | 4.64 GiB |
| ML-DSA-44 | 162,428 | 32,470,200 (31,709.2 KiB) | 16,325,001 (15,942.4 KiB) | 45,549.7 KiB/s | 160,135.6 MiB | 3,753.18 GiB | 3,734.28 GiB |
| ML-DSA-65 | 221,991 | 44,382,800 (43,342.6 KiB) | 22,309,749 (21,786.9 KiB) | 62,248.2 KiB/s | 218,841.3 MiB | 5,129.09 GiB | 5,103.65 GiB |
| Falcon-512 | 44,910 | 8,966,600 (8,756.4 KiB) | 4,517,073 (4,411.2 KiB) | 12,603.4 KiB/s | 44,309.0 MiB | 1,038.49 GiB | 1,032.50 GiB |
| SLH-DSA-128s | 526,640 | 105,312,600 (102,844.3 KiB) | 52,920,153 (51,679.8 KiB) | 147,656.7 KiB/s | 519,105.5 MiB | 12,166.54 GiB | 12,107.64 GiB |
| Hybrid BLS + ML-DSA-65 | 222,040 | 44,716,000 (43,668.0 KiB) | 22,319,451 (21,796.3 KiB) | 62,275.3 KiB/s | 218,936.4 MiB | 5,131.32 GiB | 5,104.78 GiB |
| Hybrid BLS + ML-DSA-44 | 162,477 | 32,803,400 (32,034.6 KiB) | 16,334,703 (15,951.9 KiB) | 45,576.7 KiB/s | 160,230.7 MiB | 3,755.41 GiB | 3,735.41 GiB |

## Epoch certificates per day (4 per day)

| Scheme | n=10 | n=25 | n=50 | n=100 |
|---|---|---|---|---|
| BLS only (today) | 80 B; 320 B/day | 100 B; 400 B/day | 134 B; 536 B/day | 201 B; 804 B/day |
| ML-DSA-44 | 16,986 B; 67,944 B/day | 41,226 B; 164,904 B/day | 82,434 B; 329,736 B/day | 162,427 B; 649,708 B/day |
| ML-DSA-65 | 23,209 B; 92,836 B/day | 56,339 B; 225,356 B/day | 112,660 B; 450,640 B/day | 221,990 B; 887,960 B/day |
| Falcon-512 | 4,708 B; 18,832 B/day | 11,408 B; 45,632 B/day | 22,798 B; 91,192 B/day | 44,909 B; 179,636 B/day |
| SLH-DSA-128s | 55,038 B; 220,152 B/day | 133,638 B; 534,552 B/day | 267,258 B; 1,069,032 B/day | 526,639 B; 2,106,556 B/day |
| Hybrid BLS + ML-DSA-65 | 23,258 B; 93,032 B/day | 56,388 B; 225,552 B/day | 112,709 B; 450,836 B/day | 222,039 B; 888,156 B/day |
| Hybrid BLS + ML-DSA-44 | 17,035 B; 68,140 B/day | 41,275 B; 165,100 B/day | 82,483 B; 329,932 B/day | 162,476 B; 649,904 B/day |

## Public keys

| Scheme | Key bytes per validator (raw) | Committee n=10 | n=25 | n=50 | n=100 | Epoch record keys n=100 (2n, wire) | Registry slots | Registry SSTORE gas |
|---|---|---|---|---|---|---|---|---|
| BLS only (today) | 96 | 960 | 2,400 | 4,800 | 9,600 | 19,400 (18.9 KiB) | 4 | 88,400 |
| ML-DSA-44 | 1,312 | 13,120 | 32,800 | 65,600 | 131,200 | 262,800 (256.6 KiB) | 42 | 928,200 |
| ML-DSA-65 | 1,952 | 19,520 | 48,800 | 97,600 | 195,200 | 390,800 (381.6 KiB) | 62 | 1,370,200 |
| Falcon-512 | 897 | 8,970 | 22,425 | 44,850 | 89,700 | 179,800 (175.6 KiB) | 30 | 663,000 |
| SLH-DSA-128s | 32 | 320 | 800 | 1,600 | 3,200 | 6,600 (6.4 KiB) | 2 | 44,200 |
| Hybrid BLS + ML-DSA-65 | 2,048 | 20,480 | 51,200 | 102,400 | 204,800 | 410,200 (400.6 KiB) | 66 | 1,458,600 |
| Hybrid BLS + ML-DSA-44 | 1,408 | 14,080 | 35,200 | 70,400 | 140,800 | 282,200 (275.6 KiB) | 46 | 1,016,600 |

## Limits

| Scheme | n | Certificate gossip payload (est.) | vs 12,000 | Vote request with n missing parents | vs 1 MiB | Epoch record + certificate (keys + sigs) | vs 1 MiB |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 10 | 904 | fits | 9,853 | fits | 2,220 | fits |
| BLS only (today) | 25 | 1,419 | fits | 36,768 | fits | 5,150 | fits |
| BLS only (today) | 50 | 2,278 | fits | 115,993 | fits | 10,034 | fits |
| BLS only (today) | 100 | 3,995 | fits | 403,193 | fits | 19,801 | fits |
| ML-DSA-44 | 10 | 17,810 | over | 178,913 | fits | 43,466 | fits |
| ML-DSA-44 | 25 | 42,545 | over | 1,064,918 | over | 107,126 | fits |
| ML-DSA-44 | 50 | 84,578 | over | 4,230,993 | over | 214,034 | fits |
| ML-DSA-44 | 100 | 166,221 | over | 16,625,793 | over | 425,427 | fits |
| ML-DSA-65 | 10 | 24,033 | over | 241,143 | fits | 62,489 | fits |
| ML-DSA-65 | 25 | 57,658 | over | 1,442,743 | over | 154,239 | fits |
| ML-DSA-65 | 50 | 114,804 | over | 5,742,293 | over | 308,260 | fits |
| ML-DSA-65 | 100 | 225,784 | over | 22,582,093 | over | 612,990 | fits |
| Falcon-512 | 10 | 5,532 | fits | 56,133 | fits | 22,888 | fits |
| Falcon-512 | 25 | 12,727 | over | 319,468 | fits | 56,558 | fits |
| Falcon-512 | 50 | 24,942 | over | 1,249,193 | over | 112,898 | fits |
| Falcon-512 | 100 | 48,703 | over | 4,873,993 | over | 224,909 | fits |
| SLH-DSA-128s | 10 | 55,862 | over | 559,433 | fits | 55,898 | fits |
| SLH-DSA-128s | 25 | 134,957 | over | 3,375,218 | over | 135,488 | fits |
| SLH-DSA-128s | 50 | 269,402 | over | 13,472,193 | over | 270,758 | fits |
| SLH-DSA-128s | 100 | 530,433 | over | 53,046,993 | over | 533,439 | fits |
| Hybrid BLS + ML-DSA-65 | 10 | 24,082 | over | 241,633 | fits | 64,478 | fits |
| Hybrid BLS + ML-DSA-65 | 25 | 57,707 | over | 1,443,968 | over | 159,138 | fits |
| Hybrid BLS + ML-DSA-65 | 50 | 114,853 | over | 5,744,743 | over | 318,009 | fits |
| Hybrid BLS + ML-DSA-65 | 100 | 225,833 | over | 22,586,993 | over | 632,439 | fits |
| Hybrid BLS + ML-DSA-44 | 10 | 17,859 | over | 179,403 | fits | 45,455 | fits |
| Hybrid BLS + ML-DSA-44 | 25 | 42,594 | over | 1,066,143 | over | 112,025 | fits |
| Hybrid BLS + ML-DSA-44 | 50 | 84,627 | over | 4,233,443 | over | 223,783 | fits |
| Hybrid BLS + ML-DSA-44 | 100 | 166,270 | over | 16,630,693 | over | 444,876 | fits |

rounds per second 2.8571, rounds per day 246,857.1, slot gas 22100
