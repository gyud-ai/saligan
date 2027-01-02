# ADR: Allow passkeys that aren't quantum-safe only by policy

Type: project
Status: proposed
Classification: security

## Problem

People may sign with passkeys. In December 2026, [most passkeys](https://passkeys.dev/docs/reference/credential-managers/alg-support/) could only make ES256 signatures, which aren't safe against a future quantum computer. Checkpoints always need a quantum-safe signature. We have to settle whether a person's signature does too.

The decision to [let host applications turn signing on or off](../../accepted/security/2027-01-01-turn-signing-by-people-on-or-off.md) left this open.

## Proposal

Saligan accepts an ES256 passkey only if the host application's signing policy lists that type. By default, it doesn't. The checking tool always names a signature that isn't quantum-safe.

The [design](../../../specs/design/04-signing.md#which-signatures) lists the types.

## Alternatives considered

- **Never accept them.** Every signature would be quantum-safe. But many people couldn't sign at all with the passkeys they have.
- **Always accept them.** It would be easiest to use. But a host application could end up relying on the weaker kind without having chosen it.

## Acceptance criteria

- Tests show that an ES256 signature is refused while the policy doesn't list it.
- Tests show that the checking tool names the type in its result.

There is no TLA+ model for which types are allowed.

## Risks

- **Whoever has a strong enough quantum computer could forge new ES256 signatures.** One that a final round already covers keeps its value. So ES256 must be refused for new events before such computers exist, and somebody has to notice in time.
- **A host application may switch it on** without understanding this, so the documentation has to be clear.
