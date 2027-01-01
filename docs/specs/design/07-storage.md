# Storage behind a port

Saligan doesn't require a certain database. Its rules talk to a **port**, a short list of things that any storage must be able to do. An **adapter** does them for one kind of storage. This is also known as ports and adapters, or hexagonal architecture.

```mermaid
flowchart LR
  A[Host application] --> R[Saligan's rules]
  R --> P{{Storage port}}
  P --> G[PostgreSQL adapter]
  P --> S[SQLite adapter, with or without SQLCipher]
  P -.-> O[Other storage, later]
```

The proposal is to check the port on PostgreSQL and SQLite first, because they differ so much: one is a server with many savers at once, the other a file with one.

**Storage never changes the formats.** The same events, times, names and secrets give the same fingerprints everywhere, and one checking tool reads them all. A table layout is one adapter's own business. The tables in [08-database.md](08-database.md) are for the first two adapters only.

## What goes on which side

| Saligan's rules, written once | The adapter |
| --- | --- |
| Numbers, secrets, seals and fingerprints | Stores bytes and gives the same bytes back |
| Whether a resend matches | Finds an idempotency key in a family |
| Signing rules, openings, restarts and checkpoints | Locks a ledger, and reads and writes what it is told |

If the storage is on another computer, the [connection to it is encrypted](02-names-and-checkpoints.md#protecting-the-connections).

An adapter never computes a fingerprint and never decides whether a change is allowed. So a new one can't get those rules wrong.

## The port

The host application opens a transaction in its own database and hands it over. The adapter works inside it and never commits it. The host application does that.

So it's the host application that sees when a commit's result isn't known, for example because the connection was lost. It must treat the change as "not known", never as saved or failed, and send it again with the same idempotency key. It must not delete that key before the result is known. Otherwise the resend would be saved as a new change.

| Used for | What the adapter does |
| --- | --- |
| Saving | Lock a ledger and read its last number |
| | Find an idempotency key in the whole family |
| | Add entries with their events, and move the last number, together |
| Ledgers | Save a new ledger's name. List the ledgers of a family. Close a ledger |
| Copied servers | Save a mark so that it survives a crash, and read all marks of a history number |
| Deleting | Delete one event's contents, or a key with its seal once the event is gone |
| Reading | Read entries and events in order, all as they were at one moment |
| Summaries | Save and read checkpoints, their signatures and the register's lines |

The outside list, the witnesses, the signing keys, the clock and the source of random bytes have ports of their own. The outside list must not be in the same storage, because a restore would take it back in time too.

## What storage must guarantee

| | Guarantee | Without it |
| --- | --- | --- |
| 1 | The host application's change and its entries are saved together, or not at all | See "When they can't be saved together" |
| 2 | One saver at a time for each ledger, until its transaction ends. The next one sees what it saved | Two events can get one number. **Can't be used** |
| 3 | What was reported as saved survives a crash or power cut | A gap without a restore. **Can't be used** |
| 4 | An idempotency key is found if it was saved before, in any ledger of the family | One change can be recorded twice. **Can't be used** |
| 5 | Bytes come back exactly as they went in | Honest records fail the check. **Can't be used** |
| 6 | After a commit whose result isn't known, the storage can be asked again, and the answer is right: the change is there in full, or not at all | The host application may drop a change or report one that isn't there. **Can't be used** |
| 7 | Reading shows one moment, not a mix | An export or a round can be wrong. **Can't be used** |
| 8 | An event's contents can be deleted while its entry stays | Contents can never be deleted. Events must then be kept somewhere else |
| 9 | Storage refuses to edit an entry | Mistakes are easier to make. Edits still show against the witnesses' copies |

Number 9 is a safety net and not what makes the ledger tamper-evident. Whoever runs a database can switch such rules off. The witnesses' copies are what an outsider relies on.

Storage that is copied for safety must be safe after a switch to the copy as well. If a copy may lack the last changes, a switch counts as a takeover, and a new ledger starts. See [05-restarts.md](05-restarts.md).

## When they can't be saved together

Guarantee 1 needs the host application's data and the ledger in the same database. If they are apart, a crash can come between the two saves:

| Order | After a crash in between |
| --- | --- |
| Ledger first, then the host application | The ledger says that something happened, and it didn't |
| Host application first, then the ledger | Something happened, and the ledger doesn't say so |

The best repair we know is a **waiting list** in the host application's own database, often called an outbox:

1. The host application saves its change and the finished event, with its idempotency key, in one transaction.
2. A worker sends each waiting event to the ledger, again and again until the ledger has it. The key stops a repeat.
3. The worker marks it as done.

In the end every change that stays on the list gets its entry. But some things are lost:

- **Protection starts later.** Until an event reaches the ledger, someone with access to the host application's database can edit or remove it, and nothing shows. If the worker stops, this can last for days.
- **An entry's number shows when it arrived,** not when the change was made.
- **The ledger can't refuse in time.** The host application's change is already saved when the ledger finds a missing signature or a closed ledger. The host application needs a way to settle that.
- **A restore of one and not the other** makes them disagree. The host application's database can go back to a time when an event was still waiting, though the ledger already has it. That is harmless. Or it can lose a change that the ledger still lists.
- **The checking tool can't see any of this.** It can check only what reached the ledger.

A commit in two phases over both databases would avoid the waiting list. We don't propose it. It needs a third part that finishes interrupted commits, and PostgreSQL's own documentation says that its command for this [isn't meant for use in applications](https://www.postgresql.org/docs/current/sql-prepare-transaction.html).

**So the first adapters save both in one transaction.** An adapter for separate storage could come later, with a different type, so that a host application can't pick it by mistake. The waiting list would be modeled before it is built. Every ledger's [opening](03-openings-and-register.md#the-opening-byte-by-byte) says which way it is saved, because an opening can't be changed later.

## The first adapters: PostgreSQL, SQLCipher and SQLite

These are where we start, not a limit. Any storage that meets the guarantees above should work, once it has an adapter that passes the shared tests. None has been built or tested yet.

| | PostgreSQL | SQLite with SQLCipher | Plain SQLite |
| --- | --- | --- | --- |
| What it is | A database server | A database file inside the host application, encrypted | The same, without encryption |
| Adapter | Planned first | Planned first | The same as for SQLCipher. Tested, but not promised in version 0.1 |
| Who can read the file | Whoever runs the server | Whoever has the key | **Whoever has the file** |

SQLCipher is [a fork of SQLite that encrypts the database file](https://github.com/sqlcipher/sqlcipher). It behaves like SQLite when it gets no key. So we propose one adapter with the same tables for both, and the shared tests run on each.

**Which versions.** We propose these for version 0.1, and an adapter is called supported only once the shared tests have passed on them:

| | Versions | Why |
| --- | --- | --- |
| PostgreSQL | 18 and 19, each with its newest minor release | They are the two newest, and [get fixes until November 2030 and 2031](https://www.postgresql.org/support/versioning/). From 18 on, the server can be told to use [the key agreement that we require](02-names-and-checkpoints.md#protecting-the-connections) |
| SQLCipher | 4.22.0 or a newer 4.x | It is [the newest](https://github.com/sqlcipher/sqlcipher/blob/master/CHANGELOG.md), from December 2026, and contains SQLite 3.55.0. Nothing before 4.14.0 should be used, because those lack the fix for a [rare bug that can damage a database](https://www.sqlite.org/wal.html#walresetbug) in `WAL` mode |
| Plain SQLite | The version that comes with the adapter | The same tests run on it. We don't promise support, because anyone who gets the file can read it |

- With plain SQLite, the events and their secrets can be read by anyone who gets a copy of the file. The seals then hide nothing from them.
- Encryption doesn't make a ledger more tamper-evident. Whoever has the key can still change it.
- If SQLCipher was asked for and the file turns out not to be encrypted, the adapter must stop, not carry on.

## Encryption at rest (proposed)

Saligan's tables hold events and their secrets, so whoever can read the files can read the events. What protects the files depends on the database:

| | What it offers | What it doesn't do |
| --- | --- | --- |
| SQLCipher | It encrypts the whole database file | Hide anything from whoever has the key |
| PostgreSQL | No encryption of its own files. [Its documentation](https://www.postgresql.org/docs/current/encryption-options.html) points to an encrypted disk or file system, to `pgcrypto` for single columns, and to encrypting before the data is sent | An encrypted disk protects a stolen disk, and not a system that is running |

- **In version 0.1, Saligan doesn't encrypt events itself.** The operator encrypts the disk and the backups under PostgreSQL. Saligan can't check that, so the documentation must ask for it plainly.
- **After that, an adapter could encrypt each event and its secret itself,** with a key kept outside the database. A copied database or backup would then show no events without the key. With a key for each event, destroying that key would also make the copies in old backups unreadable. But someone has to keep those keys safe and backed up, and a lost key loses the events.
- **This can be added later.** The fingerprint covers the event as it was before encryption, so no format changes.

## A database of our own, later perhaps

The port leaves room for a database made only for ledgers. **It isn't planned.**

| It could | But |
| --- | --- |
| Accept only additions, at the lowest level | Its operator can still replace the files, so witnesses are needed all the same |
| Be run by someone other than the operator | The host application's change and the entry are then saved apart, with every loss listed above |
| Be faster for this one job | We have measured nothing that shows a need |

We would also have to get crashes, backups and copies right by ourselves, which PostgreSQL and SQLite have worked on for decades. It would still need a way to delete contents. Only a host application that kept all its data in it would get guarantee 1 back.

## The shared tests

There is one set of tests, written against the port. Every adapter runs all of it on the real storage, never on an imitation. An adapter is called supported only for the versions that passed.

| Test | Must hold |
| --- | --- |
| Many savers at once on one ledger | Numbers 1 to *n*, none twice and none missing |
| A second saver waits for a first one that is then undone | It gets the number that the first one would have had |
| The same change sent twice, one after the other and at the same moment | One set of entries, and the same answer both times |
| The same key with a different event | Refused, and nothing is kept |
| The same change after a new ledger started, with the old one still there | No second entry |
| A failure put in after each step | Neither the host application's change nor any entry is kept |
| The program is killed at random moments | After starting again, each change has all its entries or none |
| A stop right after the commit, before the answer | Everything is there, and sending again adds nothing |
| The connection is lost during the commit, and the same change is then sent again with the same key | One set of entries, whether or not the first commit worked |
| Reading an event back | The same bytes, also with unusual characters, zero bytes, an empty event and the largest one allowed |
| Reading while others save | A complete ledger up to one number |
| The program is killed right after a mark was reported as saved | The mark is still there |
| Deleting an event's contents | The contents and secret can't be read through the port. The entry and its fingerprint are the same as before |
| Deleting one of Saligan's lasting events | Refused |
| Editing or deleting an entry | Refused where the storage can. If it can't, the adapter's page says so |
| Saving into a closed ledger, a full one, or one of an older history number | Refused, and nothing is kept |
| The same made-up events, times, names and secrets on every adapter | The same fingerprints and root hashes, and exports that the checking tool passes |

An adapter adds tests of its own. For PostgreSQL, savers on different ledgers must not wait for each other. For SQLite, every connection must have the right settings.

**What the tests can't show:** that a disk really keeps what it says it kept, or that a rare mix of events never goes wrong. A power cut isn't the same as killing a program. So each adapter also has a page that says which guarantees rest on the database's own promises.

An adapter in memory helps to test the rules. It isn't storage, and passing with it proves nothing about a database.
