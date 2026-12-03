Internal. Not for publication.

# Headers carry no author signature; authorship rests on the transport identity

Status: observation, read in the code at v1.0.0; consequences inferred, not tested.

## Summary

A consensus header names its author but is not signed by that author, apart from the seed signature, which covers only the epoch, round and previous epoch record and not the header's contents.
Before voting, a validator checks that the network peer asking for the vote is the header's author, using the peer's transport identity mapped to a BLS key by the peer manager.
So authorship of an uncertified header is established only by the connection it arrives on, and once a header is certified, by the voters' signatures rather than the author's.
This was confirmed by reading; whether it matters depends on how much one trusts the peer-to-key mapping, and on whether anything ever needs to prove to a third party what an author proposed, which nothing in v1.0.0 appears to need.

## Evidence

All paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.

| Where | What it shows | How we know |
|---|---|---|
| `crates/types/src/primary/header.rs:22-54` | The header's fields: author, round, epoch, timestamp, payload, parents, latest execution block, seed signature, sub-second timestamp. No field holds a signature over the header. The author field's comment: "Must be the same primary that broadcasted the header." | read |
| `crates/types/src/primary/header.rs:42-49` | The seed signature is over the per-`(author, round)` seed message and "is constant for a given `(author, epoch, round)`"; it does not cover the header's payload, parents or timestamp. | read |
| `crates/consensus/primary/src/network/handler.rs:1009-1026` | `vote_request` receives the requesting `peer` as a `BlsPublicKey` and refuses with `PeerNotAuthor` unless it equals the header author's key. Comment: "This relies on libp2p to manage peer ids that are used to get the bls key." | read |
| `crates/consensus/primary/src/network/handler.rs:1083-1087` | A later comment relies on that check: "We have already verified committee membership with the peer check". | read |
| `crates/consensus/primary/src/network/handler.rs:1557-1575` | The voter also checks the seed signature against the author's protocol key for the voter's own view of the epoch, round and previous record. | read |
| `crates/network-libp2p/src/peers/all_peers.rs:51-62` | `bls_by_peer_id` is "the single point where a libp2p id is translated to the telcoin-domain identity"; committee members are re-bound from cached node records. | read |
| `crates/config/src/keys.rs:600-608` | The node's ed25519 network key is derived from a BLS signature made with the validator's BLS key. | read |
| `crates/consensus/primary/src/network/handler.rs:1086-1110`; `crates/consensus/primary/src/error/network.rs:268-282` | Equivocation by an author is detected locally (one vote per author per round) and answered with a local peer penalty; `PeerNotAuthor` and `AlreadyVoted` are fatal penalties for that peer on this node. | read |
| `crates/tn-reth/src/evm/block.rs:73-75` | Protocol-side slashing is not live: the `slashes` array is always empty in production builds. | read |

## Hypothesis

**What holds today (inferred).**
A certificate needs 2f+1 votes and an honest voter refuses unless the requester is the author, so a header falsely attributed to an honest author can collect at most the f faulty validators' votes and cannot be certified, as long as the transport identity holds.
The seed signature adds a second check that the author's key took part for that round, but because it is public once the author proposes and does not cover the header's contents, it does not by itself bind the author to one header.

**What could go wrong, and when.**

- **The peer-to-key mapping is the only authorship check.**
  If the mapping in `all_peers.rs` ever bound a peer id to the wrong BLS key, for example through a bug in re-binding from cached node records, honest voters could vote for headers under the wrong author's name (hypothesis).
  A signature over the header would make authorship independent of that mapping.
  It would be harmless if the mapping can only ever be populated from records verified under the same BLS key; that was not traced for this note.
- **No transferable evidence of equivocation.**
  A voter that sees two different headers from one author in one round refuses the second and penalises the peer locally, but cannot show anyone else that the author equivocated, because anyone could have written either header (inferred).
  This matters only if the protocol later wants to slash or report equivocation; today slashing is not live, so nothing consumes such evidence.
- **Same key, same failure.**
  The network key is derived from the BLS key, so someone who has the BLS secret key has both, and an author signature made with that BLS key would add nothing against key theft (inferred).
  A signature adds protection only against faults in the transport layer or the peer mapping, not against loss of the key.

**What a signature would add, and cost.**
It would let any node, at any later time, check who wrote a header without trusting the connection it came on, and would turn two conflicting headers into evidence.
It would cost one more signature in every header, one more verification for every voter on every header, and a change to the header format behind a fork gate.
The size and time costs were not measured for this note.

## How to investigate

1. Trace every path that inserts into `bls_by_peer_id` (`crates/network-libp2p/src/peers/all_peers.rs`) and confirm each one is fed only by a node record whose BLS signature and ed25519 co-signature have been verified, and that a record cannot bind one peer id to two keys.
2. List every place a header is accepted without a certificate: the vote path is one; check fetch and sync paths for any that take a header on trust.
3. Ask the maintainers whether equivocation evidence is wanted for future slashing; if so, an author signature, or votes that carry the author's own signature first, is the natural place to get it.
4. If a signature is considered, measure the per-header cost on the same benchmark harness the research used for votes (one sign per header, n-1 verifies per header across the committee).

## Files to start from

- `crates/consensus/primary/src/network/handler.rs` (lines 940-1110, 1545-1580)
- `crates/types/src/primary/header.rs` (lines 15-60, and `Header::validate`)
- `crates/network-libp2p/src/peers/all_peers.rs` (lines 40-70, 895-910)
- `crates/consensus/primary/src/certifier.rs` (the proposer's own vote and certificate assembly)
- `crates/config/src/keys.rs` (lines 595-610)

## Reproduction

None yet, and none is needed to show the observation, which is visible in the header type.
To show the consequence for a faulty mapping, a unit test in the vote handler could bind a test peer to another authority's key and check that a header naming that authority is voted for; this would demonstrate that the handler trusts the mapping, not that the mapping can be made wrong.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested, and not addressed by that review beyond a proposal that a future certificate must include the author among its post-quantum signers.
The review's reasoning is in `research/validator-signatures.md`, Part B, section B.2, and `research/hybrid-feasibility.md`, section A2, item 11.
