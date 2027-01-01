# The first entry and the register

## The register

The register is one small ledger that lists all the others and holds the shared signing rules. Without it, a ledger that is removed before any witness sees it leaves no trace outside.

1. **Register first.** A new ledger gets the next number in the register before it opens. Numbers have no gaps.
2. **Work as usual.** Saving an entry never waits for the register.
3. **Hold a round,** once an hour unless the operator sets another time. The register lists every ledger's size and root hash, including those that didn't change. A ledger that can't be reached keeps its old line, marked "not heard from".
4. **Check growth.** A ledger that no longer contains its earlier entries keeps its old line, marked "failed", and a person is alerted. The others carry on. Without that mark, it would look the same as a quiet ledger. Once such a ledger is closed, its line says "closed", still with the old size and hash. The earlier rounds keep the mark.
5. **Sign once.** The server signs one checkpoint of the register, which covers the whole round.
6. **Give a receipt.** Once the round is [final](02-names-and-checkpoints.md#witnesses), the owner gets proof that their ledger is in the register, with the witnesses' signatures.

**Rounds go by the clock,** and not by the number of entries. So a round that is missing shows that something stopped, and an entry on a quiet day doesn't wait longer than one on a busy day. The clock decides only when a round is held. The order of entries comes from their numbers. We propose that the time between rounds can be set from 5 minutes to 24 hours. Each round says how long it is until the next one is due. Otherwise nobody outside could tell a missing round from a slow schedule.

**One database in version 0.1.** We propose that a register and all its ledgers share one database at first. Several servers can still use it together. So a round reads every ledger at one moment, and no sizes or hashes travel between computers. A host application with several databases has a register in each. One register over several databases could come later, and needs its own way to show that a size really comes from the ledger that it names.

**When a ledger has failed.** Before the server marks a ledger as failed, it reads the ledger once more, in case the first reading went wrong. Once the round is recorded, nobody can take the mark back. What we propose then:

1. A person is alerted. The ledger goes on taking changes until that person acts, and so do the others.
2. The person finds out what happened. Whatever it was, nobody can show that nothing was lost in this database. So its history number changes, and every ledger in it, the register included, [starts again](05-restarts.md), with reason 4.
3. **A false alarm ends the same way.** If an operator could clear a mark, an operator who hides something could clear it too. The cost is one more set of ledgers. The old entries still check, and the host application can record an event that explains what happened.

Starting only the failed ledger again would disturb less. But whatever changed one ledger may have changed others since their last round, and the [model](../../../models/README.md) covers only the rule above.

If the register is down, open ledgers keep working and new owners wait. After a restore, we propose that an existing owner may go on once the new ledger's name is on the outside list (see [05-restarts.md](05-restarts.md)), and that its registration follows before the next round.

**Owners must get the register's name and public keys at the start.** Otherwise the whole set could be replaced, register included.

A host application with a single ledger may do without a register. The checking tool then says "Set: not checked".

A ledger's number and a round's number are unique only inside one register. After a restart the register has a new full name. So anything outside it that points to a ledger or round by number, such as a receipt, must also give the register's full name.

## The opening, byte by byte

Every ledger's first entry is its opening. It is an event with format 32,769, no signatures and no idempotency key, and its contents are never deleted.

Fields follow each other with nothing between them. Numbers are big-endian. A list starts with its count, is sorted by its bytes and has no repeats.

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Kind | 1 | 1 for an ordinary ledger, 2 for a register |
| Reason | 1 | 1: the owner's first ledger, or the first register. 2: the database was restored. 3: another server took over. 4: nobody can show that nothing was lost. 5: the signing keys were stolen |
| Saved together | 1 | 1 if the host application's changes and the entries are saved in one transaction. 0 if they are [saved apart](07-storage.md#when-they-cant-be-saved-together). The first adapters always write 1 |
| Opened by | 16 | A new random code for each opening, or all zeros if it was automatic. Only the host application's private records say who it was |
| Has a register | 1 | 1 for yes, 0 for no. A register says 0 |
| Set code | 16 | The family part of the register's name. A register gives its own. Without a register, 16 random bytes that the host application uses for all its ledgers |
| Policy | 4 + its length | The signing policy below |
| Approvals | 4 + their length | The approvals below. A length of 0 if there are none, or if the register holds them |
| Stricter rules | 2 + 2 each | Event formats for which this ledger turns signing on by itself |
| Earlier ledgers | 4 + the lines below | One line for each earlier ledger of the same family |

| Field of a line | Bytes | Value |
| --- | --- | --- |
| Name | 1 + its length | The full name |
| State | 1 | 1 if the database has it. 2 if it doesn't, so it may have held entries |
| Size | 8 | How many entries the database has. 0 for state 2 |
| Root hash | 32 | The root of those entries. All zeros for state 2 |

A first ledger with a register and signing off has an opening of 112 bytes. When it opened is its [time saved](01-entries.md#times-and-work-that-arrives-late), which every event has.

The opening doesn't list public keys to trust. Those must reach the checking tool another way, or a forger could supply both the ledger and its keys.

## The signing policy

What it means is in [04-signing.md](04-signing.md).

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Set code | 16 | The same as in the opening |
| Policy version | 4 | From 1, going up by one each time |
| Hash of the version before | 32 | SHA-256 of that policy's bytes. All zeros for version 1 |
| Signing is on for | 2 + 2 each | Event formats. Any format not listed is off |
| Allowed signature types | 1 + 1 each | 1: device key with ML-DSA-44 and Ed25519. 2: passkey with ML-DSA-44. 3: passkey with ML-DSA-65. 4: passkey with ES256 |
| Websites for passkeys | 1 + each | Each is a length byte, then the domain |
| Approvals needed | 1 | How many approvers must sign the next version. 0 if there are none |
| Approvers | 1 + 32 each | The SHA-256 hash of each approver's public keys |

A policy with everything off takes 60 bytes.

**Approvals** are a count (1 byte), then for each:

| Field | Bytes | Value |
| --- | --- | --- |
| Public keys | 1,344 | ML-DSA-44 (1,312), then Ed25519 (32). Their hash must be on the list of approvers in the version before |
| Signatures | 2,484 | ML-DSA-44 (2,420), then Ed25519 (64). Both must be valid |

Each signature covers `saligan/policy/v1`, a zero byte and the new policy's bytes.

## The register's own events

| Event | Fields, in order |
| --- | --- |
| Ledger registered (32,773) | The ledger's number (8), its name (1 + its length), the owner's tag (32) |
| Round (32,774) | The round's number (8), how many ledgers there are (8), one hash over all their lines (32), how many seconds until the next round is due (4) |
| Signing policy version (32,777) | Layout version (2), policy (4 + its length), approvals (4 + their length), the round from which it applies (8), which must be the next round after this entry |

In an ordinary ledger, **signing policy adopted** (32,778) holds a layout version (2), the policy (4 + its length), approvals (4 + their length) and stricter rules (2 + 2 each).

**The owner's tag** is HMAC-SHA-256 over the owner's private id, keyed with 32 random bytes made for that one ledger. It covers `saligan/owner/v1`, a zero byte, and the id. The id and the secret are kept elsewhere and can be deleted. Opening the tag shows whose ledger it is.

**A line in a round** describes one ledger. Line *n* is always ledger *n*, so a missing line shows. The lines are the leaves of a tree of the same kind as the entries'.

| Field | Bytes |
| --- | --- |
| `saligan/line/v1`, then a zero byte | 16 |
| The ledger's number | 8 |
| Its size | 8 |
| Its root hash | 32 |
| Its state. 1: open. 2: closed. 3: not heard from. 4: failed, which means that it isn't closed and no longer contains what its last line says. 5: [not yet confirmed](05-restarts.md#confirmed-later), or registered and not opened yet | 1 |
| The signing policy version it follows | 4 |

The server itself writes the state, so a dishonest one can write "open" for a ledger that failed. The [checking tool](06-checking-tool.md#the-checks) therefore compares the sizes and hashes, whatever the state says.

**A ledger in state 5 keeps its old line,** like one that wasn't heard from. For a new ledger that is a size of 0 and the hash of an empty tree, which is SHA-256 of nothing. So a round never vouches for entries that aren't confirmed, and the line still shows that the ledger exists. A ledger's first line with a policy version comes from its opening. Until it opens, the line gives version 0.

Without the label, a line is 53 bytes. With 10,000 ledgers and hourly rounds, that is about 4.6 GB a year for a witness that keeps every line.

## A change of keys

Proposed, for format 32,771. What it means is in [02](02-names-and-checkpoints.md#changing-the-servers-keys). The [model](../../../models/README.md) of key changes has such an entry, but not its bytes.

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Old pair | 32 | SHA-256 of both old public keys, ML-DSA-44 (1,312 bytes) and then Ed25519 (32 bytes) |
| New pair | 1,344 | The new public keys, in the same order |

That is 1,378 bytes. The entry carries no signature of its own. The checkpoint that covers it is signed with both pairs, which shows that the server holds the new keys and that the old ones agree. A pair that is replaced because it was stolen isn't recorded this way, because every ledger then starts again.

## The confirmation

Proposed, for format 32,770. What it waits for is in [05](05-restarts.md#confirmed-later).

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| Rests on | 1 | 1: a final round of the register. 2: the witnesses' answers alone, for a register, or for a ledger without one |
| Register | 1 + its length | The register's full name. A length of 0 for 2 |
| Round | 8 | The round's number. 0 for 2 |
| Checkpoint's size | 8 | Of the register's checkpoint for that round. 0 for 2 |
| Checkpoint's root hash | 32 | The same. All zeros for 2 |
| Witnesses that answered | 1 + 32 each | For each, SHA-256 of its public key as C2SP writes it in a [verifier key](https://c2sp.org/signed-note@v1.1.0): the byte or bytes for the kind of signature, and then the key. Sorted, with no repeats |
| Earlier ledgers | 4 + the lines below | At least one line for each earlier ledger of the family. Sorted, with no repeats |

| Field of a line | Bytes | Value |
| --- | --- | --- |
| Name | 1 + its length | The full name |
| Result | 1 | 1: the newest state that an answering witness holds, not counting any with result 3. For an earlier register, this is the round that was taken back. 2: there is no such state, and the round has no line for it. 3: a witness holds this newer state, and a person [decided to leave it out](05-restarts.md#if-the-register-is-restored) |
| Size | 8 | 0 for 2 |
| Root hash | 32 | All zeros for 2 |
| Round | 8 | The round in which a witness holds this state. For an earlier register, its newest round. 0 if there is none |

Result 3 comes in addition to a line with result 1 or 2 for the same name. Say a witness holds round 10 with only one of the server's signatures, and a person goes back to round 9. Then round 9 has result 1, and round 10 has result 3. If nothing older is held, the name has result 2 and result 3. So what a person left out stays visible for good.

## Proof for one event

It takes two steps: from the event's entry to its ledger's root hash, and from the ledger's line in a round to the register's checkpoint. An owner's receipt covers only the second. [10-export.md](10-export.md#receipts) says what has to be added for the first.
