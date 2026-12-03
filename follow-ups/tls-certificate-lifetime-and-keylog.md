Internal. Not for publication.

# The node's TLS certificate never expires, and TLS key logging follows an environment variable

Status: two observations, read in the code at v1.0.0 and in the pinned crate sources; consequences inferred, not tested.

## Summary

Each libp2p swarm in the node makes a self-signed TLS certificate with a fresh ECDSA P-256 key when it starts, and the certificate is valid from 1975 to the year 4096 with no way to revoke it.
So if the private key of any certificate a node has ever presented were exposed, it would keep authenticating that node's network identity for as long as the identity key stays the same, which is as long as the validator keeps its BLS key.
Separately, the TLS library writes every session's secrets to a file whenever the `SSLKEYLOGFILE` environment variable is set in the node's environment; the repository's rule that it must be unset is documentation and CI only.
Both were confirmed by reading; neither has been seen to cause harm, and both depend on conditions (key exposure, a misconfigured environment) that were not observed.

## Evidence

All `TN` paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.
Crate sources were read from the local cargo registry at the versions the node's `Cargo.lock` pins: `libp2p-tls` 0.7.0 (`Cargo.lock:5164-5165`), `rcgen` 0.13.2 (`:6874-6875`), `rustls` 0.23.46 (`:8628-8629`).

**Certificate lifetime.**

| Where | What it shows | How we know |
|---|---|---|
| `libp2p-tls` 0.7.0, `src/certificate.rs:87-117` | `generate` makes a new key with `rcgen::KeyPair::generate_for(P2P_SIGNATURE_ALGORITHM)` and builds the certificate from `rcgen::CertificateParams::default()`, changing only the distinguished name and adding the libp2p extension; validity is not set. | read |
| `rcgen` 0.13.2, `src/certificate.rs:92-96` | The default validity: "not_before and not_after set to reasonably long dates", 1975-01-01 to 4096-01-01. | read |
| `libp2p-tls` 0.7.0, `src/lib.rs:42-46`, `:71-74` | `make_client_config` and `make_server_config` each call `certificate::generate`, so each configuration gets its own key and certificate. | read |
| `patches/libp2p-quic/src/config.rs:131-140` | `Config::new` builds one client and one server TLS configuration; the swarm keeps them for its lifetime. | read |
| `crates/network-libp2p/src/consensus.rs:953-958` | Each swarm is built with `with_quic_config`, so the configurations are made once per swarm at start-up (primary and each worker). | read |
| `libp2p-tls` 0.7.0, `src/certificate.rs:379-386` | A receiving peer rejects a certificate only if it is outside its validity period, which a default certificate is not until 4096. No revocation check was found in the verifier. | read |
| `crates/config/src/keys.rs:600-608` | The network identity key, which signs the certificate's key inside the libp2p extension, is derived from the BLS key, so it changes only if the BLS key changes. | read |

**Key logging.**

| Where | What it shows | How we know |
|---|---|---|
| `libp2p-tls` 0.7.0, `src/lib.rs:65`, `:90` | Both configurations set `crypto.key_log = Arc::new(rustls::KeyLogFile::new())`. | read |
| `rustls` 0.23.46, `src/key_log_file.rs:79-96` | `KeyLogFile::new` reads `SSLKEYLOGFILE` and, if it names a file, opens it for appending and writes session keys to it; if unset, it does nothing. | read |
| `rustls` 0.23.46, `src/key_log_file.rs:30-35` | The file is created with mode `0o600` on Unix. | read |
| `docs/transport-patches/libp2p-quic/README.md:210-219` | "Production policy: **`SSLKEYLOGFILE` must be unset in every node process.**" CI runs with it removed. | read |
| `git grep -n SSLKEYLOGFILE` in `TN` | Matches only under `docs/`, `etc/transport-patches/` (CI scripts) and a `patches/quinn-proto` test helper; nothing under `crates/` or `bin/` clears or checks it. | ran (read-only `git grep`) |
| `TND/lib/common.sh:3938-3995` | The deployment repository's systemd units load `node.env` and unset `TN_BLS_PASSPHRASE`, but do not mention `SSLKEYLOGFILE`; `git grep SSLKEYLOGFILE` in `TND` finds nothing. | read; ran (read-only `git grep`) |

## Hypothesis

**Certificate lifetime (inferred).**
The certificate binds a short-lived-looking key to the node's long-lived network identity, but nothing makes it short-lived: it is accepted until 4096 and cannot be revoked.
If the private key of one certificate were ever exposed, whoever held it could present that certificate and be accepted as the node at the transport layer by any peer, indefinitely, even after the node restarts with a new certificate.
Exposure could come from a memory disclosure in a running node, a crash dump, or a break of ECDSA P-256 (classical or quantum); the certificate's public key is shown to every peer the node connects to.
What would make this harmless: the certificate key never leaves process memory, and P-256 holds.
It is also limited in practice because anyone who can read the node's memory can probably read the BLS key too, which gives everything; the long validity matters most for exposures of the certificate key alone.
A validity of a few days, or tying validity to the process, would bound the damage of a single exposure; this would need either a change in `libp2p-tls` or a local patch, as the repository already carries for `libp2p-quic`.

**Key logging (inferred).**
If `SSLKEYLOGFILE` is set when the node starts, every TLS session secret, including those protected by the hybrid X25519MLKEM768 key exchange, is appended to that file.
Anyone who can read the file could decrypt recorded traffic for those sessions, and, if on the network path at the time, could also alter it, because the traffic secrets give the record-protection keys.
Consensus messages carry their own BLS signatures, so altered consensus objects would still fail verification; transaction gossip and request contents would lose confidentiality.
This is harmless as long as the variable is never set for a node process.
Under the deployment repository's systemd units the environment starts clean, so it would be set only by an operator adding it to `node.env` or the unit, or by running the node by hand from a shell that has it; the Docker start script's environment handling was not checked.

## How to investigate

1. Read the libp2p TLS specification on certificate validity and check whether other implementations use shorter validity; decide whether a local patch to `libp2p-tls` should set `not_after` to a short period and regenerate certificates on a timer.
2. Check whether rotating the certificate requires rebuilding the QUIC endpoint, and what that costs for open connections.
3. For key logging, add a start-up check in the node binary that refuses to start, or clears the variable and logs a warning, when `SSLKEYLOGFILE` is set and no explicit diagnostic option is given.
   Alternatively, patch `libp2p-tls` to install a no-op key log unless a node option enables it.
4. Read the Docker start script in `TND` (the `TN_G_SCRIPT` the Docker unit runs) to see which host environment variables reach the container.
5. Confirm that crash dumps stay disabled for node processes in every deployment form; both systemd units in `TND` set `LimitCORE=0` (`TND/lib/common.sh:3961`, `:3997`), which keeps the certificate key out of core files.

## Files to start from

- `patches/libp2p-quic/src/config.rs` (lines 125-150)
- `crates/network-libp2p/src/consensus.rs` (lines 940-970)
- `docs/transport-patches/libp2p-quic/README.md` (lines 195-225)
- `libp2p-tls` 0.7.0: `src/lib.rs`, `src/certificate.rs`, `src/verifier.rs`
- `rcgen` 0.13.2: `src/certificate.rs`
- `rustls` 0.23.46: `src/key_log_file.rs`
- `TND/lib/common.sh` (lines 3900-4000)

## Reproduction

For the certificate: a unit test that calls `libp2p_tls::certificate::generate` and parses the result with `x509-parser` would show `not_after` of 4096-01-01; a second test could check that a certificate from an earlier key is still accepted by `Libp2pCertificateVerifier` after a new one is generated.
For key logging: the repository's CI already has a positive control that sets the variable for throwaway identities and confirms secret labels are written (`docs/transport-patches/libp2p-quic/README.md:212-218`; `etc/transport-patches/qualify.py:200-211`); running a node binary under the same condition would show the same for the node.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested, and not addressed by that review.
The review's reasoning is in `research/crypto-inventory.md`, Part C, section C.1 (rows "The TLS certificate" and "All TLS session secrets").
