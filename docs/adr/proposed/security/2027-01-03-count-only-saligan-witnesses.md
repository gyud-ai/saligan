# ADR: Count only Saligan witnesses

Type: project
Status: proposed
Classification: security

## Problem

A round counts as final once more than half of the witnesses have signed the checkpoint that covers it. There are two kinds. A standard [C2SP witness](https://c2sp.org/tlog-witness@v1.1.0) signs checkpoints. A Saligan witness does the same, and also keeps the register's contents and can close an old register after a restore.

If both kinds count, a round can become final with signatures from witnesses that can't keep a copy of what it says. We have to settle which ones count, because every promise about final rounds rests on it.

## Proposal

Only Saligan witnesses count toward the signatures that make a round final. Standard witnesses may sign as extras, and the checking tool shows their signatures without counting them.

The [design](../../../specs/design/02-names-and-checkpoints.md#witnesses) has the details.

## Alternatives considered

- **Count both kinds.** Finding enough witnesses would be easier, because public ones exist already. But a final round could then be lost in a restore, and a standard witness can't promise to sign nothing more for an old register.
- **Count both, but ask for a certain number of Saligan witnesses.** This keeps some of both. But there would be two numbers to get right and to explain, and we haven't worked out which ones are safe.

## Acceptance criteria

- The checking tool's tests show that a round with only standard signatures isn't final.
- The program for a Saligan witness passes C2SP's rules for a witness, and tests cover the extra calls.
- The documentation says how to run one.

The [model of the register](../../../../models/README.md) assumes that every witness keeps the contents and can close an old register. It covers small cases only, and no standard witnesses.

## Risks

- **A Saligan witness signs even if the contents haven't arrived,** as C2SP asks. So a final round doesn't promise that several witnesses have them. The server sends them again, and the checking tool names the witnesses that lack them.
- **At least three independent parties have to run our program.** There are none yet.
- **Neither we nor the tool can tell whether they are independent** of the operator.
