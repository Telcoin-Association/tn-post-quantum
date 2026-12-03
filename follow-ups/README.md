Internal. Not for publication.

# Follow-ups noticed during the post-quantum review

These notes record things about telcoin-network v1.0.0 that the post-quantum review of 3 December 2026 noticed but did not set out to examine.
Each note stands alone and says what was read, what is inferred, and how a later session could take it further.
None has been tested on a running network, and none is rated: some may prove harmless or already known.

| Note | What it is about | Status |
|---|---|---|
| [committee-shuffle-stdrng.md](committee-shuffle-stdrng.md) | The next-committee shuffle uses `rand`'s `StdRng` and sampling helpers, whose output `rand` does not promise to keep across versions. | Confirmed in the code; the consequence across a `rand` upgrade is a hypothesis. |
| [seed-influence-by-header-choice.md](seed-influence-by-header-choice.md) | Three choices a validator controls (header timestamp near the epoch boundary, parent set, the next leader's previous-round header) that may influence the seed or its uses without losing its commit. | Code read; all three are inferred, none tested; one code comment is contradicted by the inference. |
| [headers-carry-no-author-signature.md](headers-carry-no-author-signature.md) | Headers are authenticated by the transport connection and the peer-to-key mapping, not by an author signature. | Confirmed in the code; consequences inferred. |
| [adiri-registry-swap-zero-immutables.md](adiri-registry-swap-zero-immutables.md) | The testnet's epoch-407 registry code swap installed code whose five EIP-712 immutables are zero. | Confirmed in the repository by reading and by hashing the artifact; the live testnet was not queried. |
| [tls-certificate-lifetime-and-keylog.md](tls-certificate-lifetime-and-keylog.md) | TLS certificates valid until 4096 with no revocation, and key logging enabled by `SSLKEYLOGFILE`. | Confirmed in the code and pinned crate sources; consequences inferred. |
| [bls-aggregate-verify-cost.md](bls-aggregate-verify-cost.md) | Certificate checks use `aggregate_verify` over a repeated message; `fast_aggregate_verify` would be flat in cost. | Confirmed in the code; cost figures from the research's benchmark; equivalence argued, not tested. |
| [docs-and-comments-that-disagree-with-code.md](docs-and-comments-that-disagree-with-code.md) | Checklist of documentation pages and code comments that disagree with the code, and two pieces of unused code. | Every entry confirmed by opening both sides. |
