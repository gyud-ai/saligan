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

**The time saved isn't signed,** because the server adds it later. The time done is, as part of the event.

## The signatures, byte by byte

Proposed. This is what goes into the [signatures field](01-entries.md#the-exact-bytes) of an event. Numbers are big-endian.

| Field | Bytes | Value |
| --- | --- | --- |
| How many signatures | 1 | 1 to 16. An unsigned event has no signatures field at all, only its length of 0 |
| The signatures | The lines below, for each | Sorted by the SHA-256 of their public keys. One key signs once |

| Field of a signature | Bytes | Value |
| --- | --- | --- |
| Type | 1 | As in the [signing policy](03-openings-and-register.md#the-signing-policy) |
| Public key | 2 + its length | For type 1, ML-DSA-44 and then Ed25519 (1,344 bytes). For a passkey, the COSE key exactly as it was registered |
| Random bytes from the server | 32 | The ones that were signed. Without them nobody could check the signature |
| Authenticator data | 2 + its length | From the passkey, unchanged. A length of 0 for type 1 |
| Client data | 2 + its length | The same |
| Signature | 2 + its length | For type 1, ML-DSA-44 and then Ed25519 (2,484 bytes). For a passkey, as it gives it |

With one signature of type 1, the field takes 3,870 bytes. A signature covers the whole change, and it is repeated in every event of the change that needs one. That costs some space, but no event loses its signature when another one is deleted.

**To check a signature, the tool needs every event of the change, with its secret.** If one was deleted or left out of an export, the signature is "not checked", because its part of what was signed can't be computed.

**Two separate signatures, for now.** [RFC 10073](https://www.rfc-editor.org/info/rfc10073) combines ML-DSA-44 and Ed25519 into one signature of the same size. It is meant for certificates, and was published in November 2026. We propose to keep two separate ones for device keys and approvals in version 0.1, as in checkpoints. Both must be valid. The whole pair is named in what a person signs, and in the list of approvers, so nobody can drop one without the check failing. A combined type can get a number of its own later.

## Signing while offline

**In version 0.1, a person needs a connection to sign.** This can be looked at again later.

As it stands, a person can't sign without a connection. The device needs the random bytes from the server and each event's secret, which the server makes. Both travel over an [encrypted connection](02-names-and-checkpoints.md#protecting-the-connections). Three things must be settled before offline signing could work:

- **The random bytes and secrets.** A device could fetch some while online, for one use each. Or it could make the secrets itself and send them with the events.
- **A setting that changed in the meantime.** Signing may have been turned on while the device was away. Its unsigned work is then refused, and the person has to sign it later.
- **A key that was withdrawn in the meantime.** The work is refused even if it was signed before, because only the device's own clock says when that was.

Work with signing off can still arrive late.

## Which signatures

| Type | Quantum-safe | Proposal |
| --- | --- | --- |
| Key held on the person's device by the host application's own software, with ML-DSA-44 and Ed25519 | Yes | Allow |
| Passkey with ML-DSA-44 or ML-DSA-65 | Yes | Allow |
| Passkey with ES256 | No | Allow only if the host application's signing policy lists it. The checking tool always names it |

In December 2026, most passkeys can't make quantum-safe signatures. [passkeys.dev](https://passkeys.dev/docs/reference/credential-managers/alg-support/) lists Dashlane as supporting ML-DSA-44, 1Password as having it in beta, Google as planning it, and Apple and Samsung as offering only ES256.

An ES256 signature made today keeps its value if a final round covers it: a forger with a later quantum computer can't slip a new signature into the past. ES256 must be refused for new events before such computers exist.

## Whose key it is

The exact bytes are [below](#signing-keys-byte-by-byte).

- **Adding a key** records a random code for the person, the public key, its type, and a signature made with the new key. The person's name stays in the host application's own records.
- **Replacing a key** adds the new one, signed by the old one. If the old one is lost, another registered person vouches, or the entry says that nobody did.
- **Withdrawing a key** takes effect from that entry. Earlier signatures stay valid. If it was stolen, the entry can say since when.

An operator could still register a false key for Ana. So Ana should get proof of each key added under their name. The tool says "signed by the key added in entry 12", never "signed by Ana".

**A key counts in the whole family,** like an idempotency key. So a new ledger after a restore doesn't need every key again. A key that was lost in the gap has to be added again.

### Signing keys, byte by byte

Proposed. **Signing key added** (32,775):

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Person | 16 | A random code. Only the host application's private records say who it is |
| Type | 1 | As in the signing policy |
| Public key | 2 + its length | As in a signature |
| Website | 1 + its length | The domain that the passkey belongs to. A length of 0 for type 1 |
| Vouched for by | 1 | 0: nobody. 1: an older key of the same person. 2: another registered person. For 1 and 2, the event must carry their signature |
| Random bytes from the server | 32 | New for each key |
| Authenticator data | 2 + its length | From the passkey, when it signs the proof below. A length of 0 for type 1 |
| Client data | 2 + its length | The same |
| Proof | 2 + its length | A signature by the new key |

The proof covers `saligan/key/v1`, a zero byte, the family part of the ledger's name (16), the idempotency key (1 + its length), and the fields above from the layout version to the random bytes. A passkey signs the SHA-256 hash of that as its challenge. It shows that whoever added the key could use it.

While signing is on for this kind of event, "nobody" is refused. While it is off, only "nobody" is possible, because [no signature is accepted then](#on-and-off). So a host application that wants an old key to sign for a new one has to turn signing on for added keys. The first keys are added while it is off, or someone who is already registered vouches for them.

**Signing key withdrawn** (32,776):

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Key | 32 | SHA-256 of the public key, as in what a person signs |
| Reason | 1 | 1: replaced. 2: lost. 3: stolen. 4: the person no longer acts here. 5: something else |
| Stolen since | 8 | Seconds since 1970, as somebody reported it. 0 if that isn't known, or for any other reason |

## One policy for all ledgers

The register holds the official policy. Every ledger holds a full copy, so an auditor with one ledger can check it alone.

1. The register records the new version, with its approvals and the round from which it applies. That is always the next round after the entry, so the server can't put new rules off by naming a later one.
2. A ledger may adopt it once a [final round](02-names-and-checkpoints.md#witnesses) covers it. So a restore can't leave ledgers following a version that was lost.
3. Each ledger adds an entry with a full copy. The new rules apply from its next entry.

- **Who may change it.** Each version lists the approvers' keys and how many must sign. We suggest two of three. Then a dishonest server can't loosen the rules by itself. Approvers' keys should belong to a role and not a person, because they are never deleted.
- **How late a ledger may be.** That is counted in final rounds, as [described below](#when-a-ledger-is-late).
- **How an operator could delay new rules.** While witnesses are kept away, no round is final, and the old rules go on. The tool can't tell this from an honest failure. So it shows how many rounds passed before the version was covered by a final one, and the witnesses' own times on the final rounds before and after. An operator could also never record a version that was approved. Only the approvers can notice that, so they should ask for a receipt from a final round that covers it.
- **One ledger may be stricter, never looser.** It can turn signing on by itself only if the shared policy allows at least one type of signature. Otherwise nobody could sign, and every such event would be refused.
- **Without a register,** each ledger still has its copy. But a ledger that was left behind shows only when someone compares ledgers.

**If the register restarts,** its round numbers start again:

- Before it opens, it takes the newest approved policy from [the round that it takes back](05-restarts.md#if-the-register-is-restored) or from the ledgers' copies, and repeats it in its opening.
- If it can reach neither, we propose that it opens with the newest one it has, shows as "not yet confirmed", and issues no new version until enough witnesses have answered.
- The count toward the limit goes on, with [two more rules](#when-a-ledger-is-late). Events that were already late stay late.
- Two different policies with one version number are a failure.

### When a ledger is late

Proposed. An auditor sees which rounds are final, but not when the server learned it. So the checking tool counts final rounds, and the count has to leave the server enough time to know.

**The deadline is the Nth final round that covers the new version and counts.** The rules below say which ones don't count. N is the number of witnesses, less a majority, plus three:

| Witnesses | Deadline |
| --- | --- |
| 3 or 4 | The 4th final round |
| 5 or 6 | The 5th final round |
| 7 or 8 | The 6th final round, and so on |

What a ledger saves after it was read for that round, under looser, older rules, is late.

**Why not sooner?** With three witnesses, three rounds can each be final while the server knows it of none, because the last answers haven't arrived. Then a ledger that did nothing wrong would be called late.

The count needs these rules:

- **The server asks for signatures on its newest round only,** except for a witness that missed a change of keys.
- **The last round with all four signatures from a [change of keys](02-names-and-checkpoints.md#changing-the-servers-keys) doesn't count.** The server may ask for a signature on that one much later. Leaving a round out can only move the deadline later, so it never makes an honest ledger late. We argued this by hand, and no model covers it.
- **It never assumes that a witness accepted a request.** A request names the witness's last checkpoint, and the server uses only one that the witness has reported. Otherwise several rounds could become final while the answers are held up.
- **After a restore, the count goes on.** The new register holds [no second round before it knows that its first is final](05-restarts.md#if-the-register-is-restored). Its first round counts, but is never the deadline. If the count ends there, the next round that counts is the deadline.
- **With an even number of witnesses, where [one may lie](02-names-and-checkpoints.md#witnesses), a round counts only with one signature more than a majority.** Such a witness can sign, not tell the server, and show the signature to the auditor later. With four witnesses, all four must have signed. If there are enough final rounds but too few with that signature, the tool says "not checked" and not "late". If one of the four is away for long, the count doesn't go on. With an odd number, none may lie, because two majorities may share only one witness. So a majority is enough.

The count doesn't compare clocks, and rounds don't have to carry the witnesses' signatures for it.

**What supports this.** We worked out the formula by hand. Complete searches of a small [model](../../../models/README.md) found the 4th round enough with three witnesses and with four, and the 3rd too soon with three. The 4th is too soon with five. Everything for five witnesses or more is otherwise argued by hand only. Restores were searched with three witnesses, and at most two of them. The model doesn't cover a server that hides what it knows, or a ledger that can't reach the register.

**It also assumes that only the server asks for signatures.** C2SP lets anyone hand a checkpoint to a witness. Say the server can't reach one witness, but somebody else can, and gives it several rounds in order. Those could all become final without the server knowing, and an honest ledger could be called late. This needs somebody who has the checkpoints and acts while the server is cut off. We have no rule against it yet.

**What is still open.** A register that is restored after every single round never reaches a deadline. Nor does one whose keys are changed in every round, because those rounds don't count. The rounds show each restore and each change, and the tool should list them. Whether it should also say more than "not checked" [isn't decided](09-review.md#open).

## What a signature doesn't show

- **That the person understood it.** A passkey prompt doesn't show the action. Whoever controls the web page can show one thing and have another signed, even during a normal sign-in. Installed software that shows the action and computes the hashes itself is safer.
- **That an unsigned event was really automatic.**
- **Anything about a deleted event.** Nobody can tell any more whether it was signed.
