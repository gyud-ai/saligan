# ADR: Show the domain of whoever runs the server in a ledger's name

Type: project
Status: accepted
Classification: data

## Problem

Every ledger needs a name that no other ledger has. Starting it with a web domain is a common way to do that, because only one party controls a domain at a time. We have to settle whose domain it is.

- Witnesses see the name of every ledger whose checkpoints they sign.
- The name is part of every entry's fingerprint, so it can't be changed for entries that are already made.

## Decision

A ledger's name starts with the domain of whoever runs the server. It's never a customer's domain, unless that customer runs the server.

The rest of the name is random codes. Their form is a proposed detail, in the [design](../../../specs/design/02-names-and-checkpoints.md).

## Alternatives considered

- **The domain of the customer that the ledger is about.** It would show at a glance whose ledger it is. But every witness would learn who the customers are, how many entries each one makes and when its server was restored. Saligan promises that witnesses don't learn a customer's name, unless that customer runs the server.

## Consequences

What has to be true once this is built:

- Saligan builds the name itself. The host application supplies only the domain, and Saligan refuses one that isn't in the allowed form.
- The documentation tells host applications to use the domain of whoever runs the server. Saligan can't check whose domain it is.

There is no TLA+ model for this. It's about what a name shows, not about an order of steps.

What it costs, and what could go wrong:

- **A domain can change hands.** Old ledgers keep their names and can still be checked. The signing keys show who signed, and the domain doesn't.
- **A host application can still supply a customer's domain by mistake,** and that can't be undone for entries already made.
- **Witnesses still learn who runs the server.** If a customer runs it, they learn that customer's domain, which can show who the customer is.
