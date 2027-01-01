# ADR: Delete an event's contents as a whole, and record the deletion

Type: project
Status: accepted
Classification: data

## Problem

A host application may have to erase what it recorded, for example because of a privacy law. The fingerprint is made from the whole event, so changing one word of it makes the check fail. We have to settle what can be deleted, and what stays. This decides what a fingerprint covers, so it can't be changed for entries that are already made.

## Decision

Only the contents of a whole event can be deleted, never a part of them. The entry stays for good, and the deletion gets an entry of its own.

The event's secret is deleted with it, so that nobody can test a guess against what stays. A host application that must keep some of the details records two events in one change, and later deletes only one of them.

Which of Saligan's own events can never be deleted, and what a deletion's entry says, are proposed details in the [design](../../../specs/design/01-entries.md).

## Alternatives considered

- **Let single details be deleted.** A host application could erase a name and keep the amount, without planning ahead. But each detail would need a seal and a secret of its own, which is more to build and check, and leaves more room for mistakes.

## Consequences

What has to be true once this is built:

- Tests show that after a deletion the entry and its fingerprint are unchanged, every other entry still checks, and the contents and secret can't be read through the storage port.
- The checking tool says "contents deleted" where a deletion is recorded, and "failed" where contents are missing without one.
- A TLA+ model covers deleting, including a crash halfway. There isn't one yet.

What it costs, and what could go wrong:

- **Host applications have to split their events before they record them.** Afterwards it's too late.
- **Copies can remain** in backups, logs and exports. Saligan can't remove those, and a copy that holds both the event and its secret can still be checked against the entry.
- **Some things stay for good:** that the event existed, its place in the ledger, and normally its idempotency key.
