# ADR: Keep the host application's idempotency key readable in every entry

Type: project
Status: accepted
Classification: data

## Problem

When a connection drops, a host application may send the same change twice. An idempotency key tells a resend from a new change. Outsiders should also be able to check that no change was recorded twice, so the fingerprint has to cover the key. That can't be added later to entries that are already made.

We have to settle who makes the key, what it may look like, and who can read it.

## Decision

The host application supplies the key, and Saligan stores it readable in the entry, covered by the fingerprint. Saligan doesn't make the key and doesn't check its form.

- The host application makes the key at the start of the change, and uses the same one for every resend. It must be unique.
- Anyone who is given the entries can read the key, without opening the event. Changing it later makes the check fail.
- The key stays when the event's contents are deleted, so repeats can still be found. It must therefore never hold anything personal. We recommend a random code.

The limit on its length, where it must be unique, what happens when a key arrives again, and when a key itself may be deleted are proposed details in the [design](../../../specs/design/01-entries.md).

## Alternatives considered

- **Seal the key together with the event.** This is the simplest format. But nobody could check for repeats without reading the events, or after their contents are deleted.
- **Give the key a seal and a secret of its own.** This hides it best, and it can be opened without opening the event. But every entry then needs a second secret, to hide a code that should say nothing by itself.
- **Store a hash of the key.** Repeats would show, and the key would be hidden from a casual look. But someone could try every likely order number until one fits. A shared secret would stop that, until it leaked and exposed every key.
- **Accept only random codes in a standard form.** This would stop a host application from using an email address or an order number as the key. But a host application may already have keys in another form, and Saligan still couldn't tell whether a code is really random.

## Consequences

What has to be true once this is built:

- Tests on every supported database show that a change sent twice, one after the other or at the same moment, gets one set of entries.
- The checking tool finds a repeated key without reading any event.
- The documentation for developers of host applications says plainly that the key stays readable, and must hold nothing personal.
- A TLA+ model covers resends, including after a crash and after a restore. We haven't published one yet.

What it costs, and what could go wrong:

- **A host application may put personal details in the key anyway.** Saligan won't stop it, and the key outlives the event.
- **Someone who also has the host application's logs** could match a key to a request.
- **One change recorded under two different keys isn't found.**
