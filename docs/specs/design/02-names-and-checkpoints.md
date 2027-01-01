# Names, checkpoints and witnesses

## A ledger's name

A name has four parts: `<domain>/<family>/<history>/<ledger>`. Saligan builds it, and the host application supplies only the domain.

```
example.org/00112233445566778899aabbccddeeff/0123456789abcdef0123456789abcdef/fedcba9876543210fedcba9876543210
```

| Part | What it is | Form |
| --- | --- | --- |
| Domain | The operator, which is whoever runs the server | Lowercase letters, digits, hyphens and dots, at most 156 bytes. At least two parts, the last not all digits. No dot at the end. International names in their `xn--` form |
| Family | One owner's ledgers, before and after restarts | 16 random bytes, as 32 lowercase hex characters |
| History | The database's history number, which changes after every restore and takeover | The same form |
| Ledger | This ledger alone | The same form, new for each ledger |

- There is one spelling only, so one ledger can't have two names.
- The name fits C2SP's rule for a log's origin: at most 255 bytes, with no spaces, plus signs or control characters.
- A name isn't proof of who runs a ledger. The public keys are. If a domain changes hands, old ledgers keep their names and still check.
- The domain should never be a customer's, unless that customer runs the server.

## The tree

The tree is the Merkle tree of [RFC 6962](https://www.rfc-editor.org/rfc/rfc6962.html) with SHA-256, over all entries in order. Each leaf holds the entry's 32-byte fingerprint and nothing else.

Entries count from 1 and leaves from 0: entry *n* is leaf *n* − 1. In code, an entry's number, a leaf's index and a tree's size should be three types.

## The checkpoint

A checkpoint is a [C2SP tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0) with exactly three lines of text and two signatures by the server, one of each kind below. While the server's keys are being changed it has four, two from the old pair and two from the new one.

```
<ledger's name>
<number of entries>
<root hash, in base64>

— <ledger's name> <Ed25519 signature line, in base64>
— <ledger's name> <ML-DSA-44 signature line, in base64>
```

| | Ed25519 | ML-DSA-44 |
| --- | --- | --- |
| C2SP type | `0x01`, log signature | `0x06`, checkpoint cosignature by the log itself |
| What is signed | The three lines, each with its newline | The `CosignedSubtree` structure of [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0), with the ledger's name as both the signer and the log, and a start of 0 |
| Includes a time | No | Yes, the server's own claim |
| Bytes before base64 | 68 | 2,432 |

Saligan conforms to C2SP here, and the [decision record](../../adr/accepted/security/2027-01-01-conform-to-c2sp-for-checkpoints.md) says what that means. MUST, MUST NOT and SHOULD have the meaning that [BCP 14](https://www.rfc-editor.org/info/bcp14) gives them.

What C2SP says, and how we follow it:

1. Extension lines are NOT RECOMMENDED. Saligan MUST NOT write any. The ML-DSA-44 signature wouldn't cover them.
2. Two signature lines MUST NOT have the same name and key ID. Saligan refuses a checkpoint that has them.
3. Signatures from unknown keys MUST be ignored. If a signature from a known key is wrong, the whole checkpoint SHOULD be rejected, and Saligan always does so.
4. A reader MUST accept at least 16 signatures. Saligan sets a limit above that.
5. Base64 that isn't in its one standard form MUST be rejected.

Choices that C2SP leaves to us:

1. **The checking tool MUST accept a checkpoint only if both of the server's signatures are there and valid.** C2SP asks for one, and a witness follows C2SP. ML-DSA-44 is meant to protect against quantum computers, and Ed25519 against a flaw in the newer kind.
2. A checkpoint signature with a time of 0 is refused. C2SP uses 0 for signatures on a part of the tree.
3. The two keys sign nothing but checkpoints.
4. The Ed25519 line is written first. Readers accept any order.

FIPS 204 lets a signer add a context string, and the C2SP text doesn't mention one. We propose an empty one, as [Torchwood](https://github.com/FiloSottile/torchwood) uses.

## Witnesses

A witness signs a checkpoint only if it extends the last one it accepted under that name. It checks and saves in one step, before it answers. The protocol is C2SP's [tlog-witness](https://c2sp.org/tlog-witness@v1.1.0).

As C2SP says, one valid signature from a key that the witness trusts is enough, and a wrong one from such a key is a refusal. So if one kind of signature is broken, a witness could sign a false checkpoint. The checking tool would still refuse it, because it needs both. See [below](#if-a-witness-holds-a-false-checkpoint) for what happens next.

With a register, witnesses watch the register and not every ledger. There are two kinds:

| Kind | What it checks before it signs | What it keeps |
| --- | --- | --- |
| Standard witness | That the register only grew | The latest checkpoint |
| Saligan witness | The same | Every checkpoint, and the register's contents |

**No witness checks that each ledger in a round only grew.** tlog-witness says when a witness refuses, and a ledger that shrank isn't one of the reasons. The [checking tool](06-checking-tool.md#routine-checks) finds that instead, from the register's contents that Saligan witnesses keep. So it shows only once someone runs the tool.

The register's contents reach a Saligan witness separately, because a tlog-witness request has no place for them. We propose that the server sends them first, and asks for a signature once the witness has them. A witness still has to sign if they are missing or don't match the checkpoint. It then says so to anyone who asks for its copy. [11-witness-calls.md](11-witness-calls.md) describes the calls.

**A checkpoint is final** once it has both of the server's signatures and enough witnesses have signed it. A witness saves a checkpoint before it signs, so those witnesses also hold it. Enough means **more than half of all the witnesses**, counting those that are away.

**A round is final** when the checkpoint made for it is final. A later final checkpoint protects earlier rounds too, but doesn't make them final themselves. Otherwise a round could become final long after it was held, and a time limit that starts there would be over before anyone knew.

What needs a final round:

- a ledger adopts new signing rules only once a final round covers them, and the limit for that is counted from there ([04](04-signing.md#when-a-ledger-is-late));
- an owner's receipt comes from a final round ([03](03-openings-and-register.md#the-register));
- the server's old keys are destroyed only after a final checkpoint with all four signatures, and once more than half of the witnesses say that they [use the new ones](#changing-the-servers-keys).

A round that isn't final is still evidence. If a witness holds one that contradicts the ledger, or covers more than it, that is never ignored. So a restored register doesn't limit itself to final rounds ([05](05-restarts.md#if-the-register-is-restored)).

What being final doesn't show:

- **That the records are true,** or that the server's keys weren't stolen. A thief with both keys can add false entries after the real ones, and witnesses would sign them.
- **That every ledger in it only grew.** The register can grow as it should and still list a ledger that lost entries. Only the checking tool finds that.
- **That a witness has the round's contents.** A server that skips sending them can still get signatures.
- **That nothing newer exists.** A newer round may be waiting for witnesses.

An operator can also keep witnesses away, and then no new round becomes final. That can't be prevented, but it shows: each witness's signature has a time from its own clock, so the final rounds before and after have a gap between them.

**How many witnesses.** Saligan requires at least three, each with its own key. More than half must sign before a round is final, and more than half must answer before the server signs or finishes a restore.

Any two groups of more than half share at least one witness. So two different histories can't both become final, and whoever answers includes one that holds the last final checkpoint. That holds as long as the shared witnesses aren't all dishonest:

| Witnesses | More than half | May be away | Always shared | May lie |
| --- | --- | --- | --- | --- |
| 3, the minimum | 2 | 1 | 1 | None |
| 4, what we suggest | 3 | 1 | 2 | 1 |
| 5 | 3 | 2 | 1 | None |
| 6 | 4 | 2 | 2 | 1 |

A liar can hide a round, or sign two histories. It can't forge the server's signatures. With three witnesses, one liar is enough to let two histories pass or to hide a final round in a restore. A fourth one covers that, and five don't. We propose that only Saligan witnesses count, so that losing one witness doesn't lose the only copy of the register, and because a standard witness can't [close an old register](11-witness-calls.md#closing-an-old-register). Standard ones may sign as extras.

**Who the witnesses should be.** We strongly recommend witnesses that the operator doesn't control, run by different organizations. Saligan can count keys, but it can't tell who is behind them. So this is advice and not a rule.

It matters because a witness that the operator controls is one that may lie. With one of three, or two of four, the operator could already have two histories signed, and that shows only to someone who compares the honest witnesses' copies. With more than half, the operator can have any history signed, and the signatures prove little.

**A public blockchain as an extra copy.** A host application may add an adapter that posts the register's fingerprint to one. That gives a dated copy that the operator can't quietly change. It doesn't count as a witness, because a blockchain doesn't check that the register only grew. Each post is public for good, and shows when the register was active. This is optional, and not planned for the first release.

**Before the server signs,** it asks the witnesses what they hold. It signs only if its ledger extends that. If not, it signs nothing and alerts a person. If the witnesses can't be reached, only the checkpoint waits. Saving goes on, and so do the rounds. Once the witnesses are back, the server sends them the contents of the rounds in between, and then only the newest checkpoint. It asks for an older one only when a witness missed a [change of keys](#changing-the-servers-keys), and that one is final already. A request that was held up on the way can still make an older round final later. The limit for new signing rules [allows for that](04-signing.md#when-a-ledger-is-late), but only because the server asks for its newest checkpoint alone.

## Protecting the connections

Everything of Saligan's that is sent over a network is encrypted with TLS 1.3, using the hybrid key agreement X25519MLKEM768 of [RFC 10024](https://www.rfc-editor.org/info/rfc10024). There is no fallback. Someone who records the traffic today then can't read it later with a quantum computer alone. The [decision record](../../adr/accepted/security/2027-01-01-require-hybrid-key-agreement-for-connections.md) gives the reasons.

| Connection | Who sets it up | What happens without it |
| --- | --- | --- |
| Server and witness | Saligan | Refused |
| A server's ledgers and a register on another server | Nobody yet. In version 0.1 a register and its ledgers [share one database](03-openings-and-register.md#the-register) | There is no such connection |
| Server and outside list | The host application, which provides the list | Not allowed. Saligan can't always check |
| Server and a database on another computer | The host application | Not allowed. Saligan can't always check |
| Server and people's devices | The host application | Not allowed. Saligan can't always check |
| Sending an export to an auditor | The operator | Not allowed. Saligan can't check. An export that is carried as a file needs protection of its own |

In PostgreSQL, the operator sets [`ssl_min_protocol_version` to `TLSv1.3` and `ssl_groups` to `X25519MLKEM768`](https://www.postgresql.org/docs/current/runtime-config-connection.html), and allows only encrypted connections. The default groups don't include it, and it needs a version of OpenSSL that supports it. PostgreSQL has this setting since version 18. Before that, it took [a single elliptic curve](https://www.postgresql.org/docs/17/runtime-config-connection.html). We haven't tried this yet.

This matters most where events, their secrets or exports travel. Witnesses get no event contents, so there is less to hide from a listener.

It hides what is sent, and it changes no fingerprint, checkpoint or other format. It doesn't make the ledger more tamper-evident, because that rests on the signatures and the witnesses' copies.

## Where the server's keys are kept

Proposed. Saligan signs through a port, so it doesn't need to know where the keys are. The first adapter reads both private keys from a place that the host application names when it starts.

- **Never in the same database as the ledgers,** and never in a backup of it. Otherwise whoever copies the database can sign as the server.
- **Keys in hardware or in a key service** can come later, as another adapter. We haven't checked which of them can make ML-DSA-44 signatures.
- **For both kinds of signature we propose [aws-lc-rs](https://docs.rs/aws-lc-rs/latest/aws_lc_rs/signature/index.html).** Its version 1.20.0 offers ML-DSA-44 and Ed25519 in its stable interface. We also looked at [ml-dsa](https://docs.rs/ml-dsa/), which is written in Rust alone, but says that nobody independent has audited it. We have run neither, and aws-lc-rs includes C and assembly code, so it is harder to build on some systems.
- **The checking tool should also be tested with another library** than the one that signed. Otherwise one mistake in a library could hide itself.

## Changing the server's keys

1. An entry [names the new pair](03-openings-and-register.md#a-change-of-keys) of public keys. It is in the register, or in the ledger itself if there is no register.
2. Every checkpoint that covers that entry is signed with both pairs, for as long as the old pair exists.
3. The old pair is destroyed once a checkpoint with all four signatures is final and more than half of the witnesses have said that they moved to the new pair. The first alone isn't enough, because a witness can sign such a checkpoint with the old key, without having seen the entry. A witness says so in [its state](11-witness-calls.md#the-state). After that, checkpoints are signed with the new pair only.

Signatures count as a pair: the checking tool needs both signatures of one pair that it trusts, and never one from each pair. It ignores a pair that it doesn't know. One whole pair is enough, because checkpoints from before and after the change carry only one. But if any signature from a pair that it knows is wrong, it refuses the checkpoint.

A Saligan witness moves when it accepts a checkpoint that covers that entry and has all four signatures. One valid signature is enough to sign a checkpoint, but not to change the keys. A witness that only follows the standard can't read the entry, so whoever runs it changes the keys by hand.

**A witness that was away during the change** catches up by the same rule. It can't check a checkpoint that has only the new pair, so the server first sends it one that it saved during the change, with all four signatures. With it go the entry that names the new pair, and the proofs that the checkpoint contains that entry and extends the last one this witness accepted. The witness checks all of it, moves to the new pair, and then takes the newest checkpoint. If it already signed a later checkpoint with the old key but never got the entry, the server sends the entry with a proof for that checkpoint instead, and any of the four signatures that the witness doesn't have. If it missed several changes, it goes through them one at a time, in order.

**So the server keeps two checkpoints from every change** (proposed), each with all four signatures:

- **The first one that is final,** for the checking tool, and for witnesses that hold nothing newer.
- **The last one before the old pair is destroyed,** final or not. A witness may have signed a later checkpoint with the old key without getting the entry. The first one is then too old for it, and the signatures that it misses could be gone with the old pair.

In the [model](../../../models/README.md) of key changes, a promise breaks if the server keeps only one of the two.

The last one may not be final yet. If a witness signed it much later, it could become final long after it was made, and [the count for new signing rules](04-signing.md#when-a-ledger-is-late) doesn't allow for that. So the server sends that one through the [`contents` call](11-witness-calls.md#handing-over-contents). The witness checks it by the same rules and moves to the new pair, but doesn't sign it. It does count as accepted, so the next checkpoint has to extend it. No model has key changes and this count together.

**If the old pair was stolen first,** this isn't enough, because the thief can sign too. A person then gives each witness the new pair by another way, and every ledger starts again. No model covers that new start.

## If a witness holds a false checkpoint

A witness can hold a checkpoint that contradicts the real register. It then refuses the real ones, because they don't extend it. Somebody must have stolen a key or broken a kind of signature, or the server itself signed two histories.

Nobody clears the witness. Its false checkpoint is evidence, and if a person could remove it, an operator could ask for that too. Instead:

1. The server signs nothing more, and alerts a person.
2. The witness keeps the false checkpoint, and gives it to anyone who checks.
3. A person gives every witness the new pair of keys by another way, as after a theft.
4. Every ledger starts again under a new name, the register included. The openings give the reason "the signing keys were stolen".

**What the old records are still worth.** With only one key stolen, no false round can become [final](#witnesses), so the final rounds still stand. With both stolen, rounds after the theft may be false even if they are final.

If a kind of signature is broken, new keys of that kind don't help. Saligan then needs a new kind first. What the new register takes back from the old one is an [open question](09-review.md#open). No model covers these steps.
