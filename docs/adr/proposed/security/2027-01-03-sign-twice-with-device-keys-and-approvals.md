# ADR: Use two separate signatures for device keys and approvals

Type: project
Status: proposed
Classification: security

## Problem

A person can sign an action with a key on their device, and approvers sign new versions of the signing rules. Both use ML-DSA-44 and Ed25519 together, so that one of them can fail without making forgery possible. That can be done with two separate signatures, or with one combined signature.

The form of a signature is sealed into an entry. Entries that are already made can't change it.

## Proposal

Device keys and approvals carry two separate signatures, one ML-DSA-44 and one Ed25519. Both must be valid. This is the same rule as for [checkpoints](../../accepted/security/2027-01-01-conform-to-c2sp-for-checkpoints.md).

What is signed names the whole pair of keys, so nobody can drop one signature without the check failing. The bytes are a working draft in the [design](../../../specs/design/04-signing.md#the-signatures-byte-by-byte). Passkeys aren't part of this, because they make one signature of their own kind.

## Alternatives considered

- **One combined signature,** as in [RFC 10073](https://www.rfc-editor.org/info/rfc10073). It has about the same size, and can't be split by mistake. But it was made for certificates, and was published only in November 2026. We would have two ways of using the same two kinds of key.
- **Only ML-DSA-44.** It is simpler. But a flaw in the newer kind would then be enough to forge.

## Acceptance criteria

- Tests show that an event or an approval is refused if either signature is missing or wrong, or belongs to another pair.
- Worked examples of the bytes are published, and an outside expert has reviewed them before they are frozen.

There is no TLA+ model for this. It's about how a signature is made, and not about a rule of the ledger.

## Risks

- **Each signature takes about 2.5 KB,** almost all of it for ML-DSA-44.
- **A later move to a combined signature** would need a new type, and the checking tool would have to read both for good.
