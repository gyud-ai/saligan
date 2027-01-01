# How Saligan works: the proposed design

**Status: a proposal, open for review.** There is no code in this repository yet. Nothing here is frozen, and parts will change. Please don't use it for real data. The choices that it rests on have [decision records](09-review.md#the-decisions-behind-this) of their own.

Saligan is meant to be a small Rust library that lets a host application keep an audit trail that outsiders can check. It aims to be *tamper-evident*: records can still be changed by someone with enough access, but the change shows to anyone who holds an earlier signed summary.

## The idea in one minute

1. A host application saves a change in its own database. In the same transaction, Saligan adds an **entry**: a number and a sealed fingerprint of what happened.
2. At regular times by the clock, such as once an hour, a small extra ledger, called the **register**, writes down how many entries every ledger has, and its hash. This is a **round**.
3. The server signs a short summary of the register, called a **checkpoint**. **Witnesses**, who should be independent of the operator, check that nothing earlier in the register changed, sign it too, and keep a copy.
4. Regularly, such as once a day, or whenever someone wants to know, anyone with an export, the witnesses' copies and a list of keys to trust, which must come from somewhere else, can run the **checking tool**, offline, to see whether the records still match. A daily check can be [a short one](06-checking-tool.md#routine-checks) that doesn't read old entries again, so a full one is needed now and then.

```mermaid
flowchart LR
  A[Host application] -->|saves a change| L[Ledger]
  L -->|size and hash, each round| R[Register]
  R -->|signed checkpoint| W[Witnesses]
  L -->|export| T[Checking tool]
  W -->|their copies| T
```

An event's contents can be deleted. Its entry stays, and the rest still checks out.

## Words

| Word | Meaning |
| --- | --- |
| Saligan | The library that these files describe. It runs inside the host application |
| Host application | The software that uses Saligan to keep a record. We always write both words, because "host" alone can also mean a computer |
| Server | One running copy of the host application, with Saligan inside it and the database it uses. It signs the checkpoints. We write "database server" when we mean only that |
| Operator | Whoever runs the server |
| Event | What the host application records, as bytes |
| Entry | A number and a sealed fingerprint of one event |
| Change | One action in the host application. It may record several events |
| Idempotency key | A code from the host application that tells a resend from a new change |
| Ledger | A numbered list of entries |
| Owner | Whoever a ledger is about, such as one customer. An owner has one ledger in use at a time |
| Family | All the ledgers that one owner has had |
| Register | The ledger that lists all the others |
| Round | One listing of every ledger's size and hash |
| Checkpoint | A signed statement of a ledger's name, size and hash |
| Witness | Someone who checks, signs and keeps checkpoints. They should be independent of the operator, but Saligan can't check that |
| Final | Said of a checkpoint that has both of the server's signatures and those of enough witnesses, and of the round it was made for |
| Outside list | Ledger names and server marks, kept where a restore of the database can't touch them |
| Mark | A random code that a server leaves on the outside list, so that a copy of it can be found |
| Opening | The first entry of every ledger |

"Sealed" means fingerprinted with a secret. It doesn't mean encrypted. Saligan's format doesn't encrypt events.

## Files

| File | What it covers |
| --- | --- |
| [01-entries.md](01-entries.md) | The entry's exact bytes, the idempotency key, times, and deleting contents |
| [02-names-and-checkpoints.md](02-names-and-checkpoints.md) | Ledger names, the hash tree, signatures, keys and witnesses |
| [03-openings-and-register.md](03-openings-and-register.md) | The first entry's exact bytes, and the register |
| [04-signing.md](04-signing.md) | How people sign their own actions |
| [05-restarts.md](05-restarts.md) | What happens after a restore or a takeover, and how copied servers are found |
| [06-checking-tool.md](06-checking-tool.md) | What is checked, and the results |
| [07-storage.md](07-storage.md) | What any storage must be able to do, and the tests it must pass |
| [08-database.md](08-database.md) | The tables for PostgreSQL, SQLite and SQLCipher |
| [10-export.md](10-export.md) | The file that the checking tool reads, and owners' receipts |
| [11-witness-calls.md](11-witness-calls.md) | What a Saligan witness offers besides C2SP's calls |
| [09-review.md](09-review.md) | Where the decisions are recorded, what is open, and what we'd like reviewers to look at |

## What it can't do

- Show that a record was true, or that everything was recorded.
- Fully protect entries made since the last final round.
- Say how much was lost in a restore, only that something may be missing.
- Survive enough witnesses working together with the operator, or show that they do.
- Show outsiders that one of several ledgers lost entries, until someone runs the checking tool. Witnesses check only the register.
- Find a ledger that was never registered.
- Protect a change that was saved apart from its entry, until the entry is made. The first adapters always save them together.
- Prove when something was done. Times come from computers' own clocks.
- Find every copied server at once, or at all.
- Remove copies of deleted contents from backups, exports or logs. The host application has to do that.
- Hide activity from witnesses. They see how many ledgers there are and how fast each one grows, under random codes.

## What has been checked

- The C2SP texts were read at their source on 28 December 2026. See [09-review.md](09-review.md).
- Early TLA+ models of part of an earlier version of this design were searched completely at small sizes. They cover saving, several witnesses, one change of keys, restarts and copied servers. They aren't published here yet.
- A newer [model of the register](../../../models/README.md) was searched completely at small sizes. It covers crashes, outages and restores, with three witnesses and nobody who lies.
- Three more [models](../../../models/README.md) were searched at small sizes on 1 and 2 January 2027: a server or a witness that lies, a change of the server's keys, and the deadline for new signing rules. They are separate, so none shows how these work together.
- Please still treat the design as unverified. No model that we have covers server marks, late work, signing by people, or changes with several events. None puts a liar, a change of keys and a crash together.
- No fingerprint, signature, table or example in these files has been computed or run. Sizes are arithmetic.
