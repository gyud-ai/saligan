# ADR: Turn signing by people on or off for each kind of event

Type: project
Status: accepted
Classification: security

## Problem

A ledger shows that the server recorded "Ana approved this". It doesn't show that Ana did. People could sign their own actions, but not every host application needs that, and asking for a signature every time teaches people to approve without looking.

Entries made without a place for signatures can't get one later. So we have to settle this before the first real entry.

## Decision

A host application turns signing on or off for each kind of event. It starts off.

- **On** means required: an event without a valid signature isn't saved.
- There is no "optional" setting.
- The settings are rules with a version number, recorded in the ledger. A host application can turn signing on, and off again. Each change is a new version that everyone with the ledger can see.

What a person signs, which kinds of signature are allowed, who may change the rules, and what happens to a signature that arrives while signing is off are proposed details in the [design](../../../specs/design/04-signing.md).

## Alternatives considered

- **Also offer "optional", where an event is saved with or without a signature.** It would help while people are still setting up their keys. But a dishonest server could drop a signature and record the action as unsigned, and nothing would show it.
- **Leave signing out of the first format.** There would be less to design now. But the entries made until then could never carry a signature.
- **Keep the setting only in the host application's own configuration.** This is simpler. But a server could switch signing off without leaving a trace.

## Consequences

What has to be true once this is built:

- Every event has a place for signatures from the first format on, and every ledger's first entry states its signing rules.
- Tests show that an event without a valid signature is refused while signing is on for its kind.
- The checking tool applies the rules that were in force at each entry. It reports a missing signature as failed if signing was on, and never as passed if it was off.
- A TLA+ model covers a change of rules, including during a restore, before we build signing. There isn't one yet.

What it costs, and what could go wrong:

- **A signature shows that a key was used, not that the person understood the action.** A dishonest web page can show one thing and have another signed.
- **Someone has to vouch that a key belongs to a person,** and to deal with lost and stolen keys.
- **A host application that leaves signing off gets none of this protection.** That's how every host application starts.
- **Many passkeys can't make quantum-safe signatures yet.** Whether to allow those is still open.
