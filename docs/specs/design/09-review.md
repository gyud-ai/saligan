# Decisions, open questions, and what to review

## The decisions behind this

Each of these questions has a decision record. The record says what we chose, why, and what else we considered. A maintainer has accepted all ten. They can still change, through a new record, if a review finds a good reason.

| Question | Decision record | Details |
| --- | --- | --- |
| What a ledger's name shows | [Record](../../adr/accepted/data/2027-01-01-name-ledgers-by-who-runs-the-server.md) | [02](02-names-and-checkpoints.md) |
| Deleting an event's contents | [Record](../../adr/accepted/data/2027-01-01-delete-whole-events-only.md) | [01](01-entries.md) |
| The idempotency key | [Record](../../adr/accepted/data/2027-01-01-keep-the-idempotency-key-readable.md) | [01](01-entries.md) |
| The word in every label | [Record](../../adr/accepted/data/2027-01-01-start-every-label-with-saligan.md) | [01](01-entries.md) |
| The register | [Record](../../adr/accepted/data/2027-01-01-list-all-ledgers-in-a-register.md) | [03](03-openings-and-register.md) |
| Signing by people | [Record](../../adr/accepted/security/2027-01-01-turn-signing-by-people-on-or-off.md) | [04](04-signing.md) |
| Formats and signatures of checkpoints | [Record](../../adr/accepted/security/2027-01-01-conform-to-c2sp-for-checkpoints.md) | [02](02-names-and-checkpoints.md) |
| Protecting connections | [Record](../../adr/accepted/security/2027-01-01-require-hybrid-key-agreement-for-connections.md) | [02](02-names-and-checkpoints.md) |
| Storage behind a port | [Record](../../adr/accepted/architecture/2027-01-01-keep-storage-behind-a-port.md) | [07](07-storage.md) |
| The first adapters | [Record](../../adr/accepted/architecture/2027-01-01-start-with-postgresql-and-sqlcipher-adapters.md) | [07](07-storage.md) |

Everything else in these files is a proposal, including the details of those decisions.

## Open

1. Who the witnesses should be, and what we advise about their independence, which Saligan can't check. At least three are needed, and more than half must sign. We suggest four, because with three none may lie.
2. Whether a standard witness may count toward those that must sign. It makes the same checks as a Saligan witness, but keeps no copy of the register's contents.
3. How often to hold a round, and whether to hold one early after a set number of entries. Whatever comes after the last final round isn't fully protected from outside.
4. How long a ledger may stay unconfirmed, or new signing rules may wait for a final round, before that counts as a failure. Also how to count the final rounds that a ledger has for adopting new signing rules. [04](04-signing.md#one-policy-for-all-ledgers) lists what the count has to get right. It needs a model first, and the model has to include repeated restarts of the register. If each round listed the earlier ones that the server knew to be final (see 21), the count might not need the witnesses' clocks.
5. Whether to allow passkeys that aren't quantum-safe.
6. The exact bytes of confirmations, key changes, deletions and signing-key events, the label of the owner's tag, and how signatures are laid out inside an event.
7. The export's format, and who may get events with their secrets.
8. How several servers' ledgers pass their sizes and hashes to one register safely.
9. Whether to wait for a stable tlog-proof.
10. Where signing keys are kept, and which library makes ML-DSA-44 signatures.
11. Which versions of PostgreSQL and SQLCipher to support, and whether to promise support for plain SQLite.
12. Whether to use timestamps from outside services as well.
13. Whether and when an outside expert reviews the design before the formats are frozen.
14. Whether an opening should say if the host application's changes and the entries were saved together. The first adapters always save them together, but others may not, and an opening can't be changed later.
15. Whether Saligan's format gets a time saved for every event. We propose it. It can't be added later to entries that are already made.
16. Whether people can sign while offline, and how. We propose that the first version needs a connection.
17. Whether people's device keys and the approvals of signing rules should use the combined ML-DSA-44 and Ed25519 signature of [RFC 10073](https://www.rfc-editor.org/info/rfc10073), instead of two separate ones. Checkpoints keep two, because C2SP defines no combined type.
18. Whether an adapter should encrypt events and their secrets itself, and who would keep the keys.
19. Whether to use marks to find copied servers, how often to make them, and how a host application that often has no connection can start.
20. Where to keep the record of whose ledger is whose, so that a restore can't lose it and whoever runs the outside list doesn't learn it.
21. Whether each round should carry the witnesses' signatures that made an earlier round final. An auditor could then see in the register itself which rounds were final, and a restored server could tell for each round whose signatures a later round already holds. It still couldn't tell for the newest ones. With three ML-DSA-44 signatures and hourly rounds, that adds about 64 MB a year. It would change what a round holds, so it has to be settled before the formats are frozen. We have no model of it.
22. Whether a restored register may take back a round that isn't final, as we propose, and what a person does when that round has only one of the server's two signatures.
23. How the register's contents reach the witnesses, and how a witness says that it doesn't have them, or that it moved to the server's new keys.
24. How often to run the checking tool, and how often in full. We suggest a short check once a day. Also what the tool saves between checks, and how an operator gives out only what is new.
25. What follows after a round marks a ledger as failed: whether it always has to start again, and what happens after a false alarm.
26. How a ledger that isn't confirmed yet appears in a round, and what a single ledger without a register waits for before it records what was lost.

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

Read on 28 December 2026:

| Source | State |
| --- | --- |
| [signed-note](https://c2sp.org/signed-note@v1.1.0), [tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0), [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0), [tlog-witness](https://c2sp.org/tlog-witness@v1.1.0) | Version 1.1.0, 7 October 2026 |
| [tlog-proof](https://c2sp.org/tlog-proof), [tlog-policy](https://c2sp.org/tlog-policy) | No stable version |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), ML-DSA | Final. NIST lists minor corrections for a later update. We read the page about it, not the full text |
| [FIPS 198-1](https://csrc.nist.gov/pubs/fips/198-1/final), HMAC | Listed as final. NIST has proposed to move it to SP 800-224. We read the page, not the full text |
| [RFC 9162](https://www.rfc-editor.org/info/rfc9162/) | Replaces RFC 6962, but C2SP's checkpoint text still points to RFC 6962, so we follow that. We compared neither in full |
| [WebAuthn Level 3](https://www.w3.org/TR/webauthn-3/) | W3C Recommendation, 25 August 2026. We read the parts on what is signed and on challenges |
| [RFC 9964](https://www.rfc-editor.org/rfc/rfc9964.html), ML-DSA in COSE | May 2026 |
