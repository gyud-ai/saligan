# ADR: Take back the newest round that the server signed

Type: project
Status: proposed
Classification: data

## Problem

After a restore, the register gets its contents back from the witnesses. Their copies may differ, because the last rounds may have reached only some of them. So we have to settle which round the new register takes back.

It can't always tell which rounds were final. Say there are three witnesses, and the last round was signed by the first and the second. If the first and the third answer, the server sees that round at only one of them.

## Proposal

More than half of the witnesses answer. The new register takes back the newest round that any of them holds, final or not, if both of the server's signatures on it are valid.

If a signature is missing, or two rounds contradict each other, it takes nothing and asks a person. That person finds what is missing, or leaves the round out. Whatever is left out is recorded for good, and the checking tool shows it.

The [design](../../../specs/design/05-restarts.md#if-the-register-is-restored) has the steps.

## Alternatives considered

- **Take back only rounds that are known to be final.** It sounds safer. But in the case above, the server would drop a round that was final, and forget every ledger that this round was the first to list.
- **Always ask a person.** Nothing would happen without someone looking. But most restores would then wait for an answer that the rule can give.

## Acceptance criteria

- The [model of the register](../../../../models/README.md) keeps its promises with this rule, and breaks one without it. It does, for the small cases that it covers, when nobody lies. It doesn't cover the two signatures, or what a person decides.
- Tests cover a missing signature, two rounds that contradict each other, and a round that was left out.

## Risks

- **A round that never became final can come back.** That is no loss, because the server really signed it.
- **Whoever has both of the server's keys can make such a round.** Then the keys have to be [replaced](../../../specs/design/02-names-and-checkpoints.md#changing-the-servers-keys), and what a new register takes back in that case is still open.
- **If too few witnesses answer,** the register can't start again.
