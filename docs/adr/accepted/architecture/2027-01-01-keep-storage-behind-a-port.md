# ADR: Keep storage behind a port, so that other databases can be added

Type: project
Status: accepted
Classification: architecture

## Problem

Host applications use different databases. We have to settle whether Saligan is written for one of them, or whether its rules stay separate from storage. Separating them later would mean rewriting the rules.

## Decision

Saligan's rules talk to a port: a short list of things that any storage must be able to do. Each kind of storage has an adapter that does them. We check the port on PostgreSQL and SQLite first, because they differ so much.

Not every database will do. What a storage must guarantee, and the tests that every adapter has to pass, are proposed details in the [design](../../../specs/design/07-storage.md).

This record is about the structure. [Another record](2027-01-01-start-with-postgresql-and-sqlcipher-adapters.md) says which adapters we write first.

## Alternatives considered

- **Write Saligan for one database.** There would be less to design, and we could use everything that database offers. But host applications on other databases couldn't use it, and the rules would be mixed with that database's code.
- **Write the rules again for each database.** Each version could suit its database. But the same rule would exist several times, and the copies could come to differ.

## Consequences

What has to be true once this is built:

- The crate with the rules doesn't depend on any database.
- One set of tests, written against the port, passes on real PostgreSQL and SQLite databases.
- The same made-up events, times, names and secrets give the same fingerprints on both.

There is no TLA+ model of the port. Models of the rules are planned. The earlier ones cover only part of an older design, and aren't published yet. The shared tests will cover the adapters.

What it costs, and what could go wrong:

- **The port is one more part to design,** and may turn out wrong for a database we haven't tried.
- **Special features of one database are harder to use.**
- **An adapter can claim a guarantee that its database doesn't keep.** The shared tests catch some of this, but not all.
