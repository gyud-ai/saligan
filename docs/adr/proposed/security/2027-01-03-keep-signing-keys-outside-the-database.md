# ADR: Keep the server's signing keys outside the ledgers' database

Type: project
Status: proposed
Classification: security

## Problem

The server signs every checkpoint with two private keys. Databases get copied: for backups, for tests and by thieves. If the keys are in the same database as the ledgers, whoever has a copy can sign as the server.

## Proposal

The server's private signing keys are never kept in the ledgers' database, or in a backup of it. Saligan signs through a port, and the host application says where the keys are.

The [design](../../../specs/design/02-names-and-checkpoints.md#where-the-servers-keys-are-kept) has the details.

## Alternatives considered

- **Keep them in the database, encrypted.** There would be one thing less to look after. But the key that opens them has to be kept somewhere else anyway.
- **Require special hardware or a key service.** It would protect the keys better, also while the server runs. But not every host application has one, and we haven't checked which of them can make ML-DSA-44 signatures. It can come later, as another adapter.

## Acceptance criteria

- No table of Saligan's has a place for a private key, and no function saves one there.
- The documentation tells operators to back the keys up apart from the database.

There is no TLA+ model for this. It's about where keys are kept.

## Risks

- **Operators have one more thing to look after.** If the keys are lost, the server can't sign.
- **It doesn't help against someone who controls the running server.** They can use the keys wherever they are.
- **Saligan can't stop a host application** from putting the keys into the same database by its own means.
