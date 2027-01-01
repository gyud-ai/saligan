# ADR: Conform fully to C2SP for checkpoints

Type: project
Status: accepted
Classification: security

## Problem

A checkpoint is the signed summary that witnesses keep, and outsiders' trust rests on it. People should be able to check it with tools that we didn't write. That works only if we follow a public standard exactly, and add nothing that another tool wouldn't expect. We have to settle this before anyone keeps a checkpoint.

## Decision

Saligan's checkpoints, signatures and witness requests conform to version 1.1.0 of four [C2SP](https://c2sp.org/) specifications: [signed-note](https://c2sp.org/signed-note@v1.1.0), [tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0), [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0) and [tlog-witness](https://c2sp.org/tlog-witness@v1.1.0).

The words MUST, MUST NOT and SHOULD below have the meaning that [BCP 14](https://www.rfc-editor.org/info/bcp14) gives them.

1. Saligan MUST meet every MUST and MUST NOT in those specifications that applies to what it does. It MUST also follow every SHOULD and SHOULD NOT, unless a decision record gives the reason for an exception. There are no exceptions today.
2. Saligan MUST NOT add a format, a field or a signature type of its own to a checkpoint.
3. The server MUST sign each checkpoint with an ML-DSA-44 checkpoint cosignature (type `0x06`), which C2SP recommends, and with an Ed25519 log signature (type `0x01`), which C2SP allows.
4. Saligan's checking tool MUST accept a checkpoint only if both of the server's signatures are there and valid.
5. Saligan's witness MUST follow tlog-witness as it is. It accepts a checkpoint that has a valid signature from one key it trusts, if the other checks pass. It refuses one if a signature from a key it trusts is wrong.

Rule 4 is about whom the checking tool trusts, and not about the format. C2SP sets the least that a reader has to check, and doesn't forbid asking for more. A checkpoint that passes our rule is an ordinary C2SP checkpoint to every other tool.

Requests to witnesses travel over TLS 1.3 with X25519MLKEM768, as [another record](2027-01-01-require-hybrid-key-agreement-for-connections.md) says. C2SP doesn't say how to protect the connection, so this conforms too.

If a later version of a specification changes something we rely on, moving to it needs a new record. How this looks in practice is in the [design](../../../specs/design/02-names-and-checkpoints.md).

## Alternatives considered

- **ML-DSA-44 alone.** This also conforms, and it's the type that C2SP recommends. It's simpler, with one key, one signature and no rule of our own about them. But a flaw in ML-DSA or in its code would leave nothing to fall back on, and both are newer than Ed25519. Leaving Ed25519 out would save little space: 68 bytes of each checkpoint, next to 2,432 for ML-DSA-44.
- **Ed25519 alone.** It's small, and supported almost everywhere. But it isn't quantum-safe, ledgers may be checked many years from now, and C2SP recommends ML-DSA-44.
- **Sign with both, and accept either.** This is the least that C2SP asks for. It would keep working if one of them failed. But it's then only as strong as the weaker of the two.
- **Have our witness require both too.** This is stricter. But tlog-witness says when a witness refuses a checkpoint, and a missing second signature isn't one of the reasons. We would have to record an exception, and could no longer say that we conform fully.
- **One combined signature of both kinds,** as [RFC 10073](https://www.rfc-editor.org/info/rfc10073) defines for certificates, and as [OpenSSH 10.6](https://www.openssh.com/txt/release-10.6) uses for SSH keys under the name `ssh-mldsa44-ed25519`. Nobody could accept only half of it. But C2SP defines no such type, so it wouldn't conform.
- **A format of our own,** or ML-DSA-65. Neither conforms, so nobody else's tools could check our checkpoints.

## Consequences

What has to be true once this is built:

- A table in `docs/specs/` lists every MUST and SHOULD that applies to us, and the test that covers it.
- Our code passes the specifications' own examples where they exist.
- Another project's tool accepts our checkpoints, and another project's witness signs them.
- Tests show that our tool refuses a checkpoint if either of the server's signatures is missing, wrong or from another pair of keys.
- Tests show that our witness accepts a checkpoint with one valid signature, and refuses one that also has a wrong signature from a key it trusts.
- A TLA+ model covers checkpoints and witnesses. We haven't published one yet. It won't show that the signatures themselves are sound.

What it costs, and what could go wrong:

- **We depend on decisions that C2SP makes.** A specification could change in a way that doesn't suit us.
- **Another tool may accept a checkpoint that ours refuses,** because C2SP doesn't ask for both signatures. Our own witness does too. If one of the two kinds is ever broken, or one of the two keys is stolen, a false checkpoint could get past a witness. It would still fail in the checking tool.
- **A witness that conforms to C2SP may still be refused,** if its connection doesn't offer X25519MLKEM768.
- **Checkpoints are larger.** An ML-DSA-44 signature alone is 2,420 bytes.
- **Two keys have to be kept safe,** and changed together.
- **We haven't chosen a library for ML-DSA-44.**
