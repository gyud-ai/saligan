# ADR: List all ledgers in one extra ledger, the register

Type: project
Status: accepted
Classification: data

## Problem

One ledger numbers its entries one after another, so it can't be split over several servers. A host application grows by having many ledgers, such as one for each customer. Checking each ledger alone then isn't enough:

- An auditor has to know which ledgers should exist, and only whoever runs the system could say so.
- A ledger that is removed before any witness has seen it leaves no trace outside.

A ledger's first entry says which register it belongs to, and can't be changed later. So we have to settle this before the first real ledger.

## Decision

One small extra ledger, called the register, keeps track of all the others. It lists every ledger and regularly records the state of each one, and witnesses watch it. It also holds the signing rules that all the ledgers share.

Saving an entry never waits for the register.

How often it records, what it writes down, how many witnesses must sign, and how ledgers take over new rules are proposed details in the [design](../../../specs/design/03-openings-and-register.md). So is letting a host application with a single ledger do without a register.

## Alternatives considered

- **Have witnesses watch each ledger by itself, and keep a list of names outside the servers.** This needs no extra part. But whoever runs the system also keeps that list, so it's weaker evidence, and every new ledger has to be set up with the witnesses.
- **Put everything in one ledger.** Nothing could go missing between ledgers. But all changes would wait for each other, and one customer's ledger couldn't be given to an auditor without the rest.
- **Record each ledger on a public blockchain.** Nobody could quietly change that copy. But a blockchain only stores what it's given, and doesn't check that a ledger only grew. It usually costs a fee, and depends on that chain surviving. Saligan doesn't start with one.

## Consequences

What has to be true once this is built:

- A TLA+ model covers the register through crashes, outages, restores and a dishonest server, before we build it. There isn't one yet, and its results may change the details.
- The checking tool reports a ledger that is missing from the register, or that differs from what the register recorded.
- A test shows that entries are still saved while the register is down.

What it costs, and what could go wrong:

- **It's one more part** to design, model, build and run.
- **It can't show a ledger that was never registered.**
- **It doesn't protect what came after the last state that witnesses signed.**
- **The whole set could be replaced, register included,** unless the people who rely on it get the register's name and keys at the start.
- **Anyone who reads the register learns how many ledgers there are** and how fast they grow, though not whose they are. The exception is a customer that runs the server, because the ledgers' names start with that customer's domain.
