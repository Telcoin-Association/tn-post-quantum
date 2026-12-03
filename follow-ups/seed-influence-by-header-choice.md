Internal. Not for publication.

# Ways a validator may influence the epoch seed beyond withholding its header

Status: hypotheses, inferred from code read at v1.0.0; none tested.

## Summary

The code documents one accepted way to bias the epoch seed: the committing leader can compute the seed its commit will produce and withhold its header, losing that commit.
Reading the code suggests three further choices a validator controls that also affect the seed or its uses, and none of them costs the validator its commit: how it dates a header near the epoch boundary, which parents it picks, and, for the next leader only, how it builds its previous-round header knowing the seed its own commit will use.
The last of these contradicts a code comment saying no proposer can evaluate the seed while building its header.
All three are inferred from reading the code; how often they can be used in practice, and how much they are worth, is not known.

## Evidence

All paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.
"Seed" below means the epoch seed chain value: the running hash of committed leaders' BLS seed signatures.
The commit whose time first reaches the epoch boundary closes the epoch, and its seed drives the next-committee shuffle.

**The documented residual.**

| Where | What it shows | How we know |
|---|---|---|
| `crates/types/src/primary/seed_chain.rs:20-27` | The closing leader "can therefore withhold or delay a proposal whose seed it dislikes ... at the cost of forfeiting that commit"; the residual is accepted. | read |
| `crates/types/src/primary/epoch.rs:250-258` | The same residual, described for the seed message. | read |
| `crates/types/src/primary/epoch.rs:260-267`, `:283-288` | The seed message is epoch, round and the previous epoch record's digest; BLS signing is deterministic, so the author can compute its own contribution for any round of the epoch at will. | read |

**Lever 1: dating a header near the epoch boundary.**

| Where | What it shows | How we know |
|---|---|---|
| `crates/node/src/manager/node/run_epoch.rs:809-812` | A commit closes the epoch when `output.reaches_epoch_boundary(self.epoch_boundary)` is true. | read |
| `crates/types/src/primary/output.rs:862-864` | The boundary test compares the commit timestamp with the boundary. | read |
| `crates/types/src/primary/output.rs:664-671`, `:733-747` | The commit timestamp is the leader header's `created_at`, raised only if it is not newer than the previous commit. | read |
| `crates/consensus/primary/src/network/handler.rs:1700-1716` | A voter requires a header to be newer than each parent, and there is "deliberately no lower bound on `created_at`". | read |
| `crates/consensus/primary/src/network/handler.rs:1420-1445`; `crates/config/src/network.rs:852` | A header may lead the voter's clock by up to `max_header_time_drift_tolerance`, 250 ms by default; a larger lead within the vote timeout defers the vote rather than refusing it. | read |
| `crates/consensus/primary/src/proposer.rs:463` | An unmodified proposer dates its header from its own clock, so using this lever requires modified software. | read |

From these, a leader whose commit would land within roughly the drift tolerance of the boundary can date its header just before or at the boundary, and so decide whether its own commit's seed, which it can compute, or a later commit's seed drives the shuffle (inferred).
Unlike withholding, this keeps its commit.

**Lever 2: choosing parents to add or drop a fold step.**

| Where | What it shows | How we know |
|---|---|---|
| `crates/consensus/primary/src/consensus/bullshark.rs:415-431` | Before committing a leader, earlier uncommitted leaders are committed first only if `linked` finds a path to them. | read |
| `crates/consensus/primary/src/consensus/bullshark.rs:438-453` | `linked` walks the parent sets of the newer leader's ancestors. | read |
| `crates/consensus/primary/src/consensus/bullshark.rs:288-347` | Each committed leader folds its signature into the seed in commit order. | read |

When an earlier leader lacked direct support, whether it is folded before the current leader depends on whether the current leader's chosen parents reach it (inferred).
A leader whose parent set can be chosen either way can therefore pick between two seeds without losing its commit (inferred).

**Lever 3: the next leader building its previous-round header.**

| Where | What it shows | How we know |
|---|---|---|
| `crates/consensus/primary/src/consensus/utils.rs:121-123` | "A round-`r` proposer cannot evaluate the seed while it builds its header, because the preceding commit is not yet published, so grinding its own header digest buys no chosen position." | read |
| `crates/consensus/primary/src/consensus/utils.rs:81-83` | The header digest is "proposer-grindable": payload order is not constrained, so a proposer can change its digest freely. | read |
| `crates/consensus/primary/src/consensus/utils.rs:100-108`, `:127-133` | Within each round of a commit, certificates are sorted by a hash of the seed this commit will store and the certificate digest. | read |
| `crates/types/src/primary/certificate.rs:486-488` | A certificate's digest is its header's digest. | read |
| `crates/consensus/primary/src/consensus/bullshark.rs:198-202` | Leaders are elected on even rounds only. | read |

The leader of round L knows its own round-L seed signature from the start of the epoch.
When it builds its round L-1 header it already holds the round L-2 leader's certificate and the seed before it, so it can usually predict the seed after the round L-2 commit, and from that the seed its own round-L commit will use (inferred).
Its round L-1 certificate is sorted inside its own commit by that seed, so it can vary its header digest until the sort key places its certificate near the front or back of round L-1 (inferred).
The comment at `utils.rs:121-123` holds for every proposer except this one.

**Related, already documented.**
The leader signs its seed message and builds its round-L header in one step, after the previous commit is known (`proposer.rs:443-477`), so it knows its commit's `PREVRANDAO` values before choosing its own batches (inferred).
The code already says the leader knows every `PREVRANDAO` its commit will produce (`output.rs:348-356`), so this is within the documented residual and not repeated below.

## Hypothesis

- **Shuffle.**
  If levers 1 and 2 work as read, a leader near the epoch boundary has more than one propose-or-withhold choice over the shuffle seed, and each extra choice costs it nothing.
  The shuffle only changes membership when more validators are eligible than there are seats (`crates/tn-reth/src/evm/block.rs:2222-2224`), so this is harmless while the eligible pool equals the committee size.
  Where the pool is larger, a validator with these choices could prefer seeds that seat validators it controls; repeated over many epochs this is the bias the research describes as compounding (inferred).
  It would be harmless if, in practice, commits rarely land within the timing window, or if a small number of extra choices per epoch gives no measurable advantage.
- **Order within a round.**
  If lever 3 works as read, the next leader can choose an earlier or later execution position for its own previous-round transactions within that round.
  That is an ordering advantage for the leader's own transactions, not a safety issue; it would be harmless if the position within a round carries no value for anything that leader sends.
- **What must be true for any of this.**
  The seed-signature, `PREVRANDAO` and leader-seeded ordering fork gates are active on mainnet from genesis because builds without the `adiri` feature return `true` from each gate (read: `crates/types/src/forks.rs:283-293`, `:418-428`, `:721-731`); the release image passes "none for mainnet" as its cargo features (read: `etc/Dockerfile:20-22`).
  Levers 1 and 3 need modified node software.

## How to investigate

1. For lever 1, measure how often a commit's time lands within the drift tolerance of an epoch boundary on a devnet with mainnet timing, and whether a modified leader can move its commit across the boundary while still being certified.
   Then decide whether the boundary test should use something the leader cannot choose, for example the first commit whose leader round passes a round computed at epoch start, or the median timestamp of the leader's parents.
2. For lever 2, write a consensus unit test with a DAG in which the round L-2 leader has fewer than f+1 direct supporters, and two parent sets for the round L leader, one linked and one not; confirm the seed chain value differs and both commits succeed.
3. For lever 3, write a unit test that builds rounds L-2 and L-1, computes the predicted seed for round L, and checks that a round L-1 header with a chosen payload order sorts where predicted in the round-L commit.
   If confirmed, correct the comment at `utils.rs:121-123` and decide whether the intra-round key should use a seed the next leader cannot know when building round L-1, for example the next commit's seed.
4. Confirm with the maintainers whether any of these are already known and accepted alongside issue #1247 and #1260, which the comments cite.

## Files to start from

- `crates/consensus/primary/src/consensus/bullshark.rs` (lines 190-350, 395-453)
- `crates/consensus/primary/src/consensus/utils.rs` (lines 75-135)
- `crates/types/src/primary/output.rs` (lines 320-360, 650-765, 855-865)
- `crates/types/src/primary/seed_chain.rs`, `crates/types/src/primary/epoch.rs` (lines 225-290)
- `crates/consensus/primary/src/network/handler.rs` (lines 1420-1460, 1690-1720)
- `crates/consensus/primary/src/proposer.rs` (lines 430-480)
- `crates/node/src/manager/node/run_epoch.rs` (lines 800-815)

## Reproduction

None yet: each lever needs either a modified proposer or a hand-built DAG.
The unit-test outlines in steps 2 and 3 above would show levers 2 and 3 without a network; lever 1 needs a devnet with one modified validator and an epoch length short enough to observe many boundaries.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested, and not addressed by that review, which only asks that any post-quantum replacement for the seed keep today's bias no worse.
The review's reasoning is in `research/validator-signatures.md`, Part F, section F.1 ("What a leader can still influence") and section F.2.
