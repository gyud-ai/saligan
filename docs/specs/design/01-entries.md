# Entries

An entry is a number and a 32-byte fingerprint. Think of a sealed envelope with a clear window. The event is sealed inside, and the idempotency key can be read through the window.

## The exact bytes

Fields follow each other in this order, with nothing between them. Numbers are big-endian.

**Step 1, the event seal.** HMAC-SHA-256, keyed with 32 new random bytes made for that one event. These bytes are the event's *secret*.

| Field | Bytes | Rule |
| --- | --- | --- |
| Label | 17 | `saligan/event/v1`, then one zero byte |
| Event's format | 2 | A number that says how to read the event |
| Time saved | 8 | Seconds since 1970, by the server's clock. See "Times" |
| Signatures | 4 + their length | The length, then the signatures. 0 means unsigned. See [04-signing.md](04-signing.md) |
| Event | The rest | The bytes exactly as stored |

**Step 2, the fingerprint.** SHA-256, with no secret.

| Field | Bytes | Rule |
| --- | --- | --- |
| Label | 17 | `saligan/entry/v1`, then one zero byte |
| Ledger's name | 1 + its length | The length, then the name |
| Entry's number | 8 | 1 to 2^63 − 1 |
| Idempotency key | 1 + its length | The length, then the key. 0 is only for some of Saligan's own events |
| Place in the change | 2 | 1 for the change's first event |
| Events in the change | 2 | At least 1, and never less than the place |
| Event seal | 32 | From step 1 |

Every field has a fixed size or carries its length, except the event, which comes last. So the same bytes can't be read in two ways.

Until the format is frozen, the labels end in `v0` instead of `v1`, and the final tool will refuse them.

## Rules

- **Numbers have no gaps.** A number is given while the ledger is locked, in the transaction that saves the change.
- **An event is written once.** Its stored bytes are what is checked. Nothing writes it out again, so a library that orders fields differently can't break a fingerprint.
- **The secret is never derived from a master key.** Whoever held that key could make it again after a deletion.
- **One change may record several events.** They are saved together, get numbers that follow each other, and share one idempotency key.

## The idempotency key

> **For developers of host applications:** the key stays readable for good, even after its event is deleted. Never put anything personal in it. Use a random code, such as a version 4 UUID. An order number or an email address belongs inside the event.

The host application supplies the key. Saligan doesn't make it, and doesn't check what it looks like.

| Rule | Detail |
| --- | --- |
| Form | Any bytes, 1 to 255 of them. An empty key is refused |
| Comparing | Byte for byte |
| When it is made | Once, at the start of the change and before the first try. Every resend uses the same key |
| Unique | Within a ledger and the ledgers it replaced after restores |

When a key arrives again, Saligan looks it up under the lock that gives out numbers:

| What arrives | What happens |
| --- | --- |
| The same key with the same events | Nothing is saved. The host application gets the numbers of the entries already made |
| The same key with different events | Refused. Nothing is saved, and the earlier event isn't shown |
| The same key, but the earlier contents were deleted | Nothing is saved. The host application is told that it was recorded and couldn't be compared |
| A key that was lost in a restore | Saved as a new change |

"The same events" means the same number, order, formats and bytes. Signatures and the time saved aren't compared. So a host application should build an event once and resend it unchanged.

The key gives nobody access to anything. If people can choose their own keys, one person could use another's first and block that change. Random keys prevent this.

An auditor can look for repeats with the keys, places, counts and event seals alone, without reading any event. This can't catch one change recorded under two different keys.

## Times, and work that arrives late

Saligan saves the server's time with every event. A [proposed decision record](../../adr/proposed/data/2027-01-02-save-the-servers-time-with-every-event.md) says why. The rest of this part is proposed, and is our own reasoning. No model covers it.

A computer can lose its connection and send its changes later. Each entry gets the next number when it is saved, so earlier entries never move. **The numbers show the order of saving, not the order of the work.** Two times tell the rest:

| | Time done | Time saved |
| --- | --- | --- |
| Whose clock | The computer where the work was done. It may be wrong | The server's. It is a claim too |
| Where it goes | In the host application's own event. Saligan doesn't read it | In Saligan's format, sealed with the event but outside it |
| On a resend | Stays exactly the same | Not compared. The first save keeps its time |
| Covered by a person's signature | Yes, as part of the event | No. The person signs before it is known |
| Can it be added later | Yes, by the host application, in a new format of its own | **No,** not to entries that are already made. So it is there from the start |

- **The host application writes the time done once,** together with the idempotency key, and says in the event whose clock it was. A resend with a new time is a different event, and is refused.
- **The host application must not put the time of arrival in its event.** It differs on every resend, so an honest resend would be refused. That is why Saligan needs a place of its own for it.
- **Neither time is in the clear.** Both are deleted with the event.
- **Neither time is proof.** A round shows more: an entry that is in one round and not in the round before was added to the ledger between them. The tool shows the time saved next to that, and points out a time that doesn't fit. It isn't a failure by itself, because a clock can be wrong.
- Times may go backwards from one entry to the next. Saligan never refuses an entry for that.

Actions that a person signs while offline need more. See [04-signing.md](04-signing.md).

## Format numbers

| Number | Meaning | Has a key | Contents can be deleted |
| --- | --- | --- | --- |
| 0 | Never used | | |
| 1 to 32,767 | The host application's own events | Yes | Yes |
| 32,768 to 65,535 | Saligan's own events. Saligan refuses them from a host application | | |
| 32,769 | Opening | No | No |
| 32,770 | Confirmation, after a restart | No | No |
| 32,771 | Change of the ledger's keys | No | No |
| 32,772 | Deletion of an event's contents | No | No |
| 32,773 | Ledger registered, in the register | No | No |
| 32,774 | Round, in the register | No | No |
| 32,775 | Signing key added | Yes | Yes |
| 32,776 | Signing key withdrawn | Yes | Yes |
| 32,777 | Signing policy version, in the register | No | No |
| 32,778 | Signing policy adopted | No | No |

Events that can't be deleted hold no personal data.

## Deleting an event's contents

An event is deleted whole, never in part. A host application that must keep some details records two events in one change.

| Deleted | Stays |
| --- | --- |
| The event, its format, its time saved, its signatures and its secret | The number, the fingerprint, the idempotency key, the place, the count and the event seal |

- The entry never changes, so its number, its fingerprint and the tree can still be checked. If a person signed a change of several events and one of them is deleted, that signature can't be checked any more, because it covers them all. The tool then says "not checked" for it.
- With the secret gone, nobody can test a guess against the seal.
- **The deletion is an event of its own.** It says which entry's contents were deleted, and under which rule. When it happened is its time saved. It never says what the contents were, with one exception: if it was a signing key being added or withdrawn, the deletion says which of the two. Otherwise a good signature by that key would look like one by an unknown key. This shows no name and no key.
- **A closed ledger takes no new entries.** So the deletion goes into the ledger that the family has in use, and names the ledger that the contents were in.
- **A restore can bring deleted contents back,** and lose the deletion too. The host application has to delete them again. It needs its own list of deletions, somewhere that the restore doesn't touch. It adds a deletion to that list first, and only then deletes the contents. After a crash, it goes through the list and finishes what is missing.
- If a key must go too, the host application may delete it once every event of that change is deleted. It then goes from all the entries of the change at once, together with their event seals, because a copy left on one of them would still be readable. This gets a deletion entry of its own. The check for repeats then says "not checked" for those entries, and a late resend would be saved as new.

### A deletion, byte by byte

A working draft, for format 32,772. Numbers are big-endian, and nothing stands between the fields.

| Field | Bytes | Value |
| --- | --- | --- |
| Layout version | 2 | 1 |
| What was deleted | 1 | 1: the contents of one event. 2: the idempotency key and event seals of a whole change, whose contents were already deleted |
| Ledger | 1 + its length | The full name of the ledger that it was in. A length of 0 for this one |
| First entry | 8 | The entry, or the first entry of the change |
| Number of entries | 2 | 1 for contents. For a key, all the events of the change |
| Kind of event | 1 | 1: the host application's own. 2: signing key added. 3: signing key withdrawn. 0 when a key was deleted |
| Rule | 4 | A number from the host application's own list of reasons. 0 if it gives none |
| Approved by | 16 | A random code, or all zeros if it was automatic. Only the host application's private records say who it was |

That is 35 bytes, plus the length of the name if the ledger is another one. There is no room for free text, because a deletion is never deleted and people write names into such fields.

## Why it is built this way

- **Swapping an event or a key later** would take a SHA-256 collision. This is our own reasoning, for secrets of exactly 32 bytes. Please check it.
- **The key isn't hidden,** because a random code says nothing by itself. A plain hash of the key would add no real protection: anyone could try every order number. A secret for each key would hide it, at the cost of a second secret for every entry.
- **An entry has no readable time, person, record or format.** They would stay after the contents are deleted.
- **HMAC and SHA-256 are standard. The way they are combined here is ours.**
