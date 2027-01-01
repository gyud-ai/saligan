# ADR: Save the server's time with every event

Type: project
Status: accepted
Classification: data

## Problem

Entries are numbered in the order in which they were saved. That order says nothing about when. Work can also arrive late, for example from a computer that had no connection for a while.

A host application can write its own time into an event, but not the time when the server saved it. That time differs each time the same change is sent again, so an honest resend would look like a different event and be refused.

The time would be part of what an event's seal covers. It can't be added to entries that are already made, so we have to settle this before the first real entry.

## Decision

Saligan saves a time with every event, from the server's own clock, when the event is saved.

- It is sealed together with the event, and deleted with it.
- It isn't compared when a change is sent again. The first save keeps its time.
- **It is the server's claim, and no proof of when something happened.** The checking tool says so wherever it shows the time.

Its exact place and size are proposed details in the [design](../../../specs/design/01-entries.md).

## Alternatives considered

- **Save no time.** The format would be smaller, and nobody could mistake the time for proof. The rounds already show between which two times an entry was added. But auditors would need the host application's help to read any time at all, and entries between two rounds would have none.
- **Leave it to the host application.** It knows when the work was done, and can still record that. But it can't record when the server saved it, for the reason above.
- **Get a time from an outside service for each event.** That would be stronger evidence. But saving would then depend on somebody else's service. Version 0.1 uses no such service.

## Consequences

What has to be true once this is built:

- Every entry's seal covers the time, in every adapter.
- Tests show that a resend with the same event is recognized, although the time is different.
- The checking tool points out a time that doesn't fit between the rounds around its entry, and doesn't count that as a failure by itself.

What it costs, and what could go wrong:

- **Eight more bytes for every event.**
- **A wrong clock gives wrong times,** and a dishonest server can write any time it likes. Only the rounds limit that.
- **Times can go backwards** from one entry to the next, when a clock is corrected.
- **People may still take it for proof.** So the documentation and the tool have to be clear about it.

There is no TLA+ model of this. No rule of the ledger depends on the time.
