# Telcoin Network and quantum computing

<div class="wide">

> [!NOTE]
> This page covers Telcoin Network as released in mainnet v1.0.0: what protects each main part, what a large quantum computer or other advance in code-breaking would put at risk, and how it will change.
> It gives no dates and will be updated.

## What protects what

| Part | Protected by | Exposure | Path |
|---|---|---|---|
| Ledger record | 256-bit hashes (BLAKE3, Keccak-256) | Weakened only modestly by known quantum attacks | No change planned |
| Validator votes | BLS12-381 signatures | Forgeable by a large quantum computer | Post-quantum signatures, by network upgrade |
| Randomness | Hashes of validator signatures | Predictable if validator keys are broken | Redesign to follow the validator upgrade |
| Accounts | secp256k1 signatures, as on Ethereum | Forgeable once an account's public key is known | Ethereum's post-quantum account standards, once agreed |
| Keys on disk | AES-256, keyed by a passphrase | Not meaningfully weakened | No change needed |
| Node links | Hybrid key exchange (X25519 with ML-KEM-768) | Session secrecy covered; identity checks still classical | Post-quantum identity checks planned |

- Hashes protect the record; signatures decide who may add to it.
- Telcoin Network is not yet post-quantum: it relies on elliptic-curve signatures, as Ethereum does, and plans to add post-quantum ones.

</div>

<div class="columns">

## Why the record holds

Every consensus record contains the 256-bit hash of the one before it, and every block after genesis carries the hash of the consensus record that ordered it.
Known quantum attacks weaken these hashes only modestly, so a record nodes already hold cannot be changed without changing every later record.

## What would be at risk

Validators sign with BLS12-381 and ordinary accounts with secp256k1, both elliptic-curve schemes that Ethereum also uses.
A large enough quantum computer, or a comparable advance in mathematics, could forge both.
An attacker could then take over or halt consensus, or move funds from any account whose public key is known, which includes every account that has signed a transaction on any chain.
A node joining from scratch also relies on validator signatures to tell the real history from a forged one.
No computer or mathematical method able to do this is publicly known today.
Recent official statements say that discoveries not yet made public affect some cryptography in use, pose no immediate and widespread threat, and call for a faster move to post-quantum cryptography.
This page summarises Telcoin Network's stock-take.

## How the network changes

Protocol upgrades ship in node releases and switch on at a set epoch, so every node changes rules at the same boundary.
The Adiri testnet has switched on seven protocol changes this way.
The mainnet genesis committee has ten validators, each admitted by governance, so replacing validator keys is a coordinated upgrade among known operators.

<div class="col-break"></div>

## The plan

- Validators add post-quantum signatures beside BLS through a network upgrade.
  This work falls to Telcoin Network itself, because its consensus layer is not Ethereum's.
  A committee this small can use one post-quantum signature per validator, at the cost of larger messages, without the signature-aggregation research that much larger validator sets need.
- Accounts follow Ethereum.
  The EVM community is developing post-quantum account signatures together, and Telcoin Network plans to adopt the resulting standards through an upgrade.
- Ordering and execution are separate layers, so a new account signature changes how transactions are checked, not how they are ordered.

## For holders

You do not need to do anything now.
When post-quantum accounts arrive, moving to one will probably need a step from you, and it will be announced through official Telcoin channels.
Be wary of anyone urging a "quantum migration" of your TEL: no genuine change will ever ask you to share your recovery phrase.

## For operators

No action is needed today.
Keep running signed releases, and protect your validator key and its passphrase.
Key changes will arrive as a release with step-by-step instructions.

## Contact

Email devs@telcoin.org with questions about this page.

</div>
