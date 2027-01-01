# Decisions, open questions, and what to review

## The decisions behind this

Each of these questions has a decision record. The record says what we chose, why, and what else we considered. A maintainer has accepted all of them. They can still change, through a new record, if a review finds a good reason.

| Question | Decision record | Details |
| --- | --- | --- |
| What a ledger's name shows | [Record](../../adr/accepted/data/2027-01-01-name-ledgers-by-who-runs-the-server.md) | [02](02-names-and-checkpoints.md) |
| Deleting an event's contents | [Record](../../adr/accepted/data/2027-01-01-delete-whole-events-only.md) | [01](01-entries.md) |
| The idempotency key | [Record](../../adr/accepted/data/2027-01-01-keep-the-idempotency-key-readable.md) | [01](01-entries.md) |
| The word in every label | [Record](../../adr/accepted/data/2027-01-01-start-every-label-with-saligan.md) | [01](01-entries.md) |
| A time for every event | [Record](../../adr/accepted/data/2027-01-02-save-the-servers-time-with-every-event.md) | [01](01-entries.md#times-and-work-that-arrives-late) |
| The register | [Record](../../adr/accepted/data/2027-01-01-list-all-ledgers-in-a-register.md) | [03](03-openings-and-register.md) |
| Signing by people | [Record](../../adr/accepted/security/2027-01-01-turn-signing-by-people-on-or-off.md) | [04](04-signing.md) |
| Formats and signatures of checkpoints | [Record](../../adr/accepted/security/2027-01-01-conform-to-c2sp-for-checkpoints.md) | [02](02-names-and-checkpoints.md) |
| Protecting connections | [Record](../../adr/accepted/security/2027-01-01-require-hybrid-key-agreement-for-connections.md) | [02](02-names-and-checkpoints.md) |
| Storage behind a port | [Record](../../adr/accepted/architecture/2027-01-01-keep-storage-behind-a-port.md) | [07](07-storage.md) |
| The first adapters | [Record](../../adr/accepted/architecture/2027-01-01-start-with-postgresql-and-sqlcipher-adapters.md) | [07](07-storage.md) |

Everything else in these files is a proposal, including the details of those decisions.

## Version 0.1 is kept small

The maintainer chose this on 1 January 2027. All of it can be looked at again after version 0.1.

- Rounds are held once an hour by default.
- People need a connection to sign.
- There are no timestamps from outside services.
- Saligan doesn't encrypt events itself. SQLCipher encrypts its whole database. With PostgreSQL, the operator has to encrypt the disk and the backups.

## Proposed answers

These questions were open. Each now has an answer in the design, **but none is decided yet**, and most haven't been modeled or tried.

| Question | Proposed answer | Details |
| --- | --- | --- |
| May a standard witness count? | No. Only Saligan witnesses count. Standard ones may sign as extras | [02](02-names-and-checkpoints.md#witnesses) |
| May the time between rounds be changed? | Yes, from 5 minutes to 24 hours. Each round says when the next one is due. No early rounds after a number of entries | [03](03-openings-and-register.md#the-register) |
| How long may a ledger stay unconfirmed? | There is no limit. The tool shows how long it has been | [05](05-restarts.md#confirmed-later) |
| Passkeys that aren't quantum-safe? | Only if the host application's policy lists them. The tool always names them | [04](04-signing.md#which-signatures) |
| The missing bytes? | Laid out for deletions, confirmations, key changes, signing keys, signatures and the owner's tag | [01](01-entries.md#a-deletion-byte-by-byte), [03](03-openings-and-register.md#a-change-of-keys), [04](04-signing.md#the-signatures-byte-by-byte) |
| The export's format, and who gets secrets? | One file of records, with or without contents. The operator decides who gets which | [10](10-export.md) |
| How do several servers pass sizes to one register? | Not in version 0.1. A register and its ledgers share one database | [03](03-openings-and-register.md#the-register) |
| Wait for a stable tlog-proof? | No. Receipts use the export's format, and tlog-proof can be added later | [10](10-export.md#receipts) |
| Where are the signing keys, and which library signs? | Behind a port, and never in the ledgers' database. aws-lc-rs | [02](02-names-and-checkpoints.md#where-the-servers-keys-are-kept) |
| Which databases? | PostgreSQL 18 and 19, and SQLCipher from 4.22.0. Plain SQLite is tested but not promised | [07](07-storage.md#the-first-adapters-postgresql-sqlcipher-and-sqlite) |
| Should an opening say if changes and entries are saved together? | Yes, in one byte | [03](03-openings-and-register.md#the-opening-byte-by-byte) |
| One combined signature for device keys and approvals? | No. Two separate ones in version 0.1, as in checkpoints | [04](04-signing.md#the-signatures-byte-by-byte) |
| Use marks to find copied servers? | Yes, checked before each round, once a model covers them. A server that can't reach the outside list doesn't start | [05](05-restarts.md#marks-to-find-a-copied-server-proposed) |
| Where is it kept whose ledger is whose? | As a keyed code beside each name on the outside list | [05](05-restarts.md#whose-ledger-it-was-proposed) |
| May a restored register take back a round that isn't final? | Yes. If a signature is missing, a person finds it or leaves the round out, and the confirmation records that | [05](05-restarts.md#if-the-register-is-restored) |
| How do the register's contents reach the witnesses? | Through calls of our own, next to C2SP's | [11](11-witness-calls.md) |
| How often should the tool run, and what does it save? | A short check each day and a full one each month | [06](06-checking-tool.md#routine-checks) |
| What follows after a ledger is marked failed? | A person looks. Then every ledger in that database starts again, also after a false alarm | [03](03-openings-and-register.md#the-register) |
| How does an unconfirmed ledger appear in a round? | With a state of its own and its old size | [03](03-openings-and-register.md#the-registers-own-events) |
| What does a single ledger without a register wait for? | For more than half of the witnesses to answer, like a register | [05](05-restarts.md#confirmed-later) |
| What does the server keep from a change of keys? | Two checkpoints with all four signatures: the first final one, and the last one | [02](02-names-and-checkpoints.md#changing-the-servers-keys) |
| When is a ledger late with new signing rules? | Once it was read for the 4th final round that covers them, with three or four witnesses, or the 5th with five or six, and so on. What it saves after that under looser, older rules is late. With an even number of witnesses, a round counts only with one signature more than a majority. The last round from a change of keys doesn't count, and the first round after a restore is never the deadline. A register that starts again holds no second round before its first is final | [04](04-signing.md#when-a-ledger-is-late) |
| Should rounds carry the witnesses' signatures? | No. The count doesn't need them, and three ML-DSA-44 signatures in hourly rounds would add about 64 MB a year | [04](04-signing.md#when-a-ledger-is-late) |

## Open

1. **Who the first witnesses will be.** At least three are needed. We suggest four, run by different organizations that the operator doesn't control.
2. **When an outside expert reviews the design,** and who that is. It has to happen before the formats are frozen.
3. **What the tool says if the deadline for new signing rules never comes,** because the register is restored, or its keys are changed, in every round. And what to do if [somebody other than the server](04-signing.md#when-a-ledger-is-late) hands rounds to a witness.
4. **Whether a change of keys holds together with a restore,** or with the count for new signing rules. The models cover each alone.
5. **What a new register takes back after the server's keys were stolen,** or after a witness was given [a false checkpoint](02-names-and-checkpoints.md#if-a-witness-holds-a-false-checkpoint).
6. **What comes after version 0.1:** signing while offline, one register over several databases, a host application that often has no connection, outside timestamps, and encryption by an adapter.

## Hard to change later

The first real entry fixes these for that ledger:

- what a fingerprint and an event seal cover, and their labels;
- the meaning of a format number;
- the ledger's name;
- what a leaf of the tree holds;
- what its opening says.

A new version can apply only to new entries, and the tool must then read both for good. So these parts matter most in a review.

## Questions for reviewers

Anyone may review this, and may use AI to do it. Check that a finding is real, then open an issue yourself, as the [AI policy](../../../AI_POLICY.md) explains. If a finding could help someone attack a system that follows this design, report it privately, as [SECURITY.md](../../../SECURITY.md) explains.

**The formats**
1. Can two different inputs give the same bytes in any layout?
2. Is the reasoning about swapping an event or key right, when the server itself chose the secrets?
3. After a deletion, can anything that stays be tested against a guess?
4. Is any field missing that couldn't be added later?
5. Can a signature or hash made for one purpose be passed off as another?

**The system**

6. Can a dishonest server remove, swap or rewrite something that a round covered, without a check failing?
7. Can a restore or a copied server at a bad moment hide a loss, or give one number to two things? Is the order of steps for the marks right?
8. Can a ledger get around the signing rules without it showing?
9. Does any sentence promise more than the design gives?

**Storage and the database**

10. Is there an order of steps in which the rules allow a gap, a repeat or a silent edit?
11. Does the SQL do what the text says?
12. Is a guarantee missing from the storage port, or a test that would catch an adapter that breaks one?

For each finding, please say which file and section it is in, what goes wrong with a concrete example, and how serious it is. If you only suspect a problem, say so.

## Sources

Read on 28 December 2026, unless the table says otherwise:

| Source | State |
| --- | --- |
| [signed-note](https://c2sp.org/signed-note@v1.1.0), [tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0), [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0), [tlog-witness](https://c2sp.org/tlog-witness@v1.1.0) | Version 1.1.0, 7 October 2026 |
| [tlog-proof](https://c2sp.org/tlog-proof), [tlog-policy](https://c2sp.org/tlog-policy) | No released version. Checked again on 2 January 2027 |
| [tlog-mirror](https://c2sp.org/tlog-mirror) | Version 0.1.0. Read on 2 January 2027 |
| [RFC 10073](https://www.rfc-editor.org/info/rfc10073), combined ML-DSA signatures | November 2026. We read the parts on sizes and labels on 2 January 2027 |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), ML-DSA | Final. NIST lists minor corrections for a later update. We read the page about it, not the full text |
| [FIPS 198-1](https://csrc.nist.gov/pubs/fips/198-1/final), HMAC | Listed as final. NIST has proposed to move it to SP 800-224. We read the page, not the full text |
| [RFC 9162](https://www.rfc-editor.org/info/rfc9162/) | Replaces RFC 6962, but C2SP's checkpoint text still points to RFC 6962, so we follow that. We compared neither in full |
| [WebAuthn Level 3](https://www.w3.org/TR/webauthn-3/) | W3C Recommendation, 25 August 2026. We read the parts on what is signed and on challenges |
| [RFC 9964](https://www.rfc-editor.org/rfc/rfc9964.html), ML-DSA in COSE | May 2026 |
