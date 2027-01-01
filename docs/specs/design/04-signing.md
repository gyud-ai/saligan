# People sign their own actions

Without this, a ledger shows that the server recorded "Ana approved this", not that Ana did. A host application can turn signing **on** or **off** for each kind of event. It starts off.

Only three things must be in the format from the start: the place for signatures in every event, the policy in every opening, and the format numbers. The rest can be built later. Until then every policy is "off".

## On and off

| Setting | What Saligan does |
| --- | --- |
| On | Refuses to save an event without a good signature |
| Off | Refuses to save an event that carries a signature, and says why |

There is no "optional". With it, a dishonest server could drop a signature and record the action as unsigned.

"Off" refuses a signature so that nobody believes a signature was recorded when it wasn't.

Saligan reads the setting under the lock that gives out numbers. So what counts is the setting when the event is saved. If it changed in between, nothing is saved, and the host application sends the action again, signed or unsigned, with the same idempotency key.

## Where a signature lives

The signature and the signer's public key are inside the sealed event. They are deleted with it. Neither the entry nor a witness shows that they existed.

Signing can be on for the host application's own events and for signing keys added or withdrawn. It can't be on for Saligan's other events, because those are never deleted and would keep a person's key for good. To have a deletion signed, the host application first records a signed event of its own that approves it.

## What the person signs

| Field | Bytes | What it prevents |
| --- | --- | --- |
| `saligan/action/v1`, then a zero byte | 18 | Use as another kind of signature |
| The family part of the ledger's name | 16 | Use in another owner's ledger |
| The idempotency key | 1 + its length | Use for another change |
| SHA-256 of the signer's public key | 32 | Passing it off as another key's signature |
| Random bytes from the server | 32 | Preparing or replaying a signature |
| Number of events in the change | 2 | Adding or dropping an event |
| One keyed hash for each event | 32 each | Changing any event |

Each keyed hash is HMAC-SHA-256 with that event's secret, over `saligan/signed/v1`, a zero byte, the format and the event. So deleting one event of a change leaves no way to guess it from the others.

The person's device should work these out itself, from the events it shows. Otherwise it signs whatever the server sends.

A passkey signs its own data and a "challenge". Here the challenge is the SHA-256 hash of the bytes above. The tool must also check the website and that the person unlocked the passkey. WebAuthn asks for a random challenge, and the 32 random bytes are there for that. Please check that this is enough.

How signatures are laid out inside the event isn't settled.

**The time saved isn't signed,** because the server adds it later. The time done is, as part of the event.

## Signing while offline

As it stands, a person can't sign without a connection. The device needs the random bytes from the server and each event's secret, which the server makes. Both travel over an [encrypted connection](02-names-and-checkpoints.md#protecting-the-connections). Three things must be settled before offline signing could work:

- **The random bytes and secrets.** A device could fetch some while online, for one use each. Or it could make the secrets itself and send them with the events.
- **A setting that changed in the meantime.** Signing may have been turned on while the device was away. Its unsigned work is then refused, and the person has to sign it later.
- **A key that was withdrawn in the meantime.** The work is refused even if it was signed before, because only the device's own clock says when that was.

We propose that the first version needs a connection for signed actions. Work with signing off can still arrive late.

## Which signatures

| Type | Quantum-safe | Proposal |
| --- | --- | --- |
| Key held on the person's device by the host application's own software, with ML-DSA-44 and Ed25519 | Yes | Allow |
| Passkey with ML-DSA-44 or ML-DSA-65 | Yes | Allow |
| Passkey with ES256 | No | Open. We propose to allow it, clearly labeled, and to let host applications refuse it |

In December 2026, most passkeys can't make quantum-safe signatures. [passkeys.dev](https://passkeys.dev/docs/reference/credential-managers/alg-support/) lists Dashlane as supporting ML-DSA-44, 1Password as having it in beta, Google as planning it, and Apple and Samsung as offering only ES256.

An ES256 signature made today keeps its value if a final round covers it: a forger with a later quantum computer can't slip a new signature into the past. ES256 must be refused for new events before such computers exist.

## Whose key it is

- **Adding a key** records a random code for the person, the public key, its type, and a signature made with the new key. The person's name stays in the host application's own records.
- **Replacing a key** adds the new one, signed by the old one. If the old one is lost, another registered person vouches, or the entry says that nobody did.
- **Withdrawing a key** takes effect from that entry. Earlier signatures stay valid. If it was stolen, the entry can say since when.

An operator could still register a false key for Ana. So Ana should get proof of each key added under their name. The tool says "signed by the key added in entry 12", never "signed by Ana".

## One policy for all ledgers

The register holds the official policy. Every ledger holds a full copy, so an auditor with one ledger can check it alone.

1. The register records the new version, with its approvals and the round from which it applies. That is always the next round after the entry, so the server can't put new rules off by naming a later one.
2. A ledger may adopt it once a [final round](02-names-and-checkpoints.md#witnesses) covers it. So a restore can't leave ledgers following a version that was lost.
3. Each ledger adds an entry with a full copy. The new rules apply from its next entry.

- **Who may change it.** Each version lists the approvers' keys and how many must sign. We suggest two of three. Then a dishonest server can't loosen the rules by itself. Approvers' keys should belong to a role and not a person, because they are never deleted.
- **How late a ledger may be.** We suggest about two more final rounds after the first one that covers the version. Entries saved after that under looser, older rules are late. Exactly how to count is [still open](09-review.md#open), and needs a model first. Whatever we choose has to meet these conditions:
  - A ledger isn't late because witnesses couldn't be reached, or because one signed an old round late.
  - An entry isn't late if it was saved before the ledger could have adopted the version.
  - The server can't keep the count from finishing while rounds go on becoming final. What we propose for restarts, below, doesn't meet this yet.
  - The result doesn't depend on comparing different witnesses' clocks, unless we can say how far apart they may be.
  - Where the evidence doesn't settle it, the tool says "not checked".
- **How an operator could delay new rules.** While witnesses are kept away, no round is final, and the old rules go on. The tool can't tell this from an honest failure. So it shows how many rounds passed before the version was covered by a final one, and the witnesses' own times on the final rounds before and after. An operator could also never record a version that was approved. Only the approvers can notice that, so they should ask for a receipt from a final round that covers it.
- **One ledger may be stricter, never looser.** It can turn signing on by itself only if the shared policy allows at least one type of signature. Otherwise nobody could sign, and every such event would be refused.
- **Without a register,** each ledger still has its copy. But a ledger that was left behind shows only when someone compares ledgers.

**If the register restarts,** its round numbers start again:

- Before it opens, it takes the newest approved policy from [the round that it takes back](05-restarts.md#if-the-register-is-restored) or from the ledgers' copies, and repeats it in its opening.
- If it can reach neither, we propose that it opens with the newest one it has, shows as "not yet confirmed", and issues no new version until enough witnesses have answered.
- We propose that the limit starts again from its first final round. Events that were already late stay late. But repeated restarts could then keep putting the limit off. Whether the count can carry on across a restart is part of the same open question. Until then, the tool should at least show how many restarts there were since the policy was approved.
- Two different policies with one version number are a failure.

## What a signature doesn't show

- **That the person understood it.** A passkey prompt doesn't show the action. Whoever controls the web page can show one thing and have another signed, even during a normal sign-in. Installed software that shows the action and computes the hashes itself is safer.
- **That an unsigned event was really automatic.**
- **Anything about a deleted event.** Nobody can tell any more whether it was signed.
