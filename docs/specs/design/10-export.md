# The export

**A working draft.** An export is the file that an operator gives to an owner or an auditor. The [checking tool](06-checking-tool.md) reads it. A Saligan witness receives the register's contents in [the same format](11-witness-calls.md).

Nothing in an export has to be trusted. The tool computes every fingerprint again and compares the result with the witnesses' copies. If an idempotency key was deleted, the fingerprint can't be computed again. That is then "not checked", and the tool checks only the fingerprint's place in the tree. The keys to trust never come from the export.

## Who may get one

The operator decides, because Saligan doesn't know who may see what. There are two kinds:

| Kind | What it holds | What can be checked |
| --- | --- | --- |
| Full | Everything, with the events and their secrets | Everything |
| Without contents | The same, but without the events, their formats, times, signatures and secrets | Numbers, fingerprints, hashes, growth, the register and repeats. The other checks are "not checked" |

- **A full export can be read by whoever holds it.** It needs the same protection as the database, and the deletions that come later don't reach it.
- **An export can hold a single event with its contents.** Each event has a secret of its own, so showing one doesn't open the others. If a person signed a change of several events, [the signature can be checked](04-signing.md#the-signatures-byte-by-byte) only with all of them.
- **Both kinds show the idempotency keys.** That is one more reason to use [random codes](01-entries.md#the-idempotency-key).
- **We suggest that the host application records each export** as an event of its own: what was given out, and to whom, by a random code.

## The file

Numbers are big-endian. A file starts with `saligan/export/v1` and a zero byte (18 bytes). Then come the records, one after another:

| Field | Bytes |
| --- | --- |
| Type of record | 2 |
| Length of its contents | 4 |
| Contents | As long as that says |

| Type | Record | Contents, in order |
| --- | --- | --- |
| 1 | Ledger | Name (1 + its length), number of its first entry in this file (8), number of its last one (8). Both are 0 if the file has none of its entries |
| 2 | Entry | Described below. It belongs to the ledger record before it |
| 3 | Checkpoint | The text with its signature lines, exactly as C2SP writes it |
| 4 | Lines of a round | The register's name (1 + its length), the round's number (8), the number of the first line in this record (8), how many lines there are (4), and the lines. Each is 53 bytes, as in [03](03-openings-and-register.md#the-registers-own-events) but without its label |
| 5 | Proof that a ledger only grew | The ledger's name (1 + its length), the smaller size (8), the larger size (8), and the hashes (1 + 32 each) |
| 6 | Proof that something is in a tree | Which tree: 1 for a ledger's entries, 2 for a round's lines (1). The name of the ledger or register (1 + its length), the round's number or 0 (8), the number of the entry or line (8), the tree's size (8), and the hashes (1 + 32 each) |
| 7 | End | SHA-256 of every byte before this record (32) |

The proofs are those of [RFC 6962](https://www.rfc-editor.org/rfc/rfc6962.html), with the hashes in its order.

**An entry** is:

| Field | Bytes | Value |
| --- | --- | --- |
| Number | 8 | |
| Fingerprint | 32 | |
| Window | 1 | 1 if the next four fields follow. 0 if the key was deleted, and then they don't |
| Idempotency key | 1 + its length | A length of 0 for an event that has none |
| Place in the change | 2 | |
| Events in the change | 2 | |
| Event seal | 32 | |
| Contents | 1 | 1 if the next five fields follow. 2 if they were deleted. 3 if they were left out of this export |
| Event's format | 2 | |
| Time saved | 8 | |
| Signatures | 4 + their length | |
| Secret | 32 | |
| Event | 4 + its length | |

"Left out" and "deleted" are the operator's words. If the operator says "deleted", the tool looks for the deletion. If it says "left out", the result is "not checked", and the tool lists those entries. An operator could write "left out" to hide contents that are missing, so an auditor who was promised a full export should ask about each one.

## Rules for reading

- **A file is read from start to end,** and records are checked as they come, so a large file doesn't have to fit in memory.
- **Anything that breaks a rule here is a failure:** an unknown type, a length that doesn't fit, bytes left over, numbers out of order, or a missing end. An unknown version in the first line is a failure too. The tool then says that it may be too old.
- **The end record finds a file that was cut off or damaged.** It proves nothing about who made the file.
- **The entries of a ledger are in order and have no gaps** between the first and last number of its record. Single entries each get a ledger record of their own, with a proof of type 6. The tool then checks [only those](06-checking-tool.md#single-entries).

| Limit | Value |
| --- | --- |
| An event | 16 MiB |
| The signatures of one event | 256 KiB |
| One record | 18 MiB |
| Lines in one record of type 4 | 65,536. A longer round takes several |
| Hashes in one proof | 63, as in C2SP |
| Signature lines in one checkpoint | 64 |

Saligan refuses to save an event that is over the first two limits, so every entry fits in an export. We chose these numbers ourselves, and haven't measured anything.

## Only what is new

A [short check](06-checking-tool.md#routine-checks) starts from the last checkpoint that the checker saved. The checker tells the operator its size. The export then holds only later entries, with a proof of type 5 from each round to the next for every ledger that changed.

## Receipts

An owner's [receipt](03-openings-and-register.md#the-register) is a small export:

- the register's final checkpoint, with its signature lines;
- the entry that registered the ledger, which ties its number to its name, and a proof of type 6 for it;
- the entry of the round, and a proof of type 6 for it;
- the ledger's line in that round, and a proof of type 6 for it.

**A receipt covers the ledger and not any one event.** To show that one event was recorded, the export also holds that event's entry, and a proof of type 6 from it to the size and root hash in the ledger's line. The tool checks both kinds like any other export.

C2SP is working on a format for such proofs, [tlog-proof](https://c2sp.org/tlog-proof). On 2 January 2027 it had no released version. We don't wait for it, and can offer it as well once it is stable. It would cover only the step from an entry of the register to its checkpoint.
