# ADR: Write the PostgreSQL and SQLCipher adapters first

Type: project
Status: accepted
Classification: architecture

## Problem

Saligan's rules talk to storage [through a port](2027-01-01-keep-storage-behind-a-port.md), so they aren't tied to one database. A port that nobody has used is only a guess, so we have to choose which adapters to write first.

## Decision

The first two adapters we write are for PostgreSQL and for SQLCipher, which is SQLite with encryption.

They're a starting point, not a limit. Saligan should work with any storage that meets the port's guarantees, once someone writes an adapter and it passes the shared tests. No adapter has been built or tested yet.

SQLCipher's database is a file and needs no network. A PostgreSQL database on another computer is reached over TLS 1.3 with X25519MLKEM768, as [another record](../security/2027-01-01-require-hybrid-key-agreement-for-connections.md) requires.

Which versions to support, and whether to promise support for plain SQLite too, is still open. The guarantees and the tests are proposed details in the [design](../../../specs/design/07-storage.md).

## Alternatives considered

- **Write only one adapter first.** It would be less work. But a port tried on one database can easily fit only that one.
- **Start with a database made only for ledgers.** It could accept nothing but additions. But making a database reliable is a large project of its own. The port leaves room for one later. It isn't planned.

We haven't compared other existing databases for this.

## Consequences

What has to be true once this is built:

- Both adapters pass the same shared tests on real databases.
- The rules contain nothing that is specific to either database.
- The documentation says what an adapter for another database has to guarantee, and how to test it.

There is no TLA+ model for this. It's about which adapters come first, not about a rule.

What it costs, and what could go wrong:

- **Two databases don't show that every other one will work.** Some can't meet the guarantees.
- **Until someone writes another adapter,** host applications on other databases can't use Saligan.
