# Key exchange probe, 3 December 2026

Internal evidence for one statement: two nodes built from telcoin-network v1.0.0 negotiate the hybrid key exchange group X25519MLKEM768 for their QUIC connections.
`research/crypto-inventory.md`, Part C, section C.3, describes the method and the result.

| File | What it is |
|---|---|
| `main.rs` | The probe. It builds TLS configurations with `libp2p-tls` the way `libp2p-quic` does, connects a client to a server over UDP on the loopback interface, and prints the group each side negotiated. It then runs further handshakes in memory to show the fallbacks. |
| `Cargo.toml` | The probe's manifest, pinned to the versions in the node's `Cargo.lock` at v1.0.0. |
| `output.txt` | The probe's full output from the run of 3 December 2026. |
| `harness-results/` | Output of the repository's own `testing/quic-handshake` harness, re-run the same day at the v1.0.0 pins. |

## Reproduce

1. Put `main.rs` in `src/` beside `Cargo.toml` in an empty directory outside any checkout of the node.
2. Copy `patches/quinn-proto` from telcoin-network at tag `v1.0.0` to `../quinn-proto` relative to that directory, and copy the node's `Cargo.lock` in as the starting lockfile.
3. Run `cargo run --release` with `SSLKEYLOGFILE` unset.

The probe contacts nothing but its own two endpoints.
It shows what the released library versions negotiate with each other; it is not an observation of the live network.
