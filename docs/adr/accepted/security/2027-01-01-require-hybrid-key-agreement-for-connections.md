# ADR: Require TLS 1.3 with X25519MLKEM768 for everything sent over a network

Type: project
Status: accepted
Classification: security

## Problem

Saligan's data travels over networks: checkpoints go to witnesses, events may come from people's devices, and a database may be on another computer. Someone can record that traffic today and keep it. If it's protected only by a traditional key agreement, a large enough quantum computer could open it later. We have to settle how data is protected on the way before the first version sends any.

## Decision

Everything of Saligan's that is sent over a network is encrypted with TLS 1.3, using the hybrid key agreement X25519MLKEM768 of [RFC 10024](https://www.rfc-editor.org/info/rfc10024). This holds from the first version, and there is no fallback.

- **Where Saligan makes or accepts the connection,** such as with a witness, it refuses one that uses anything else.
- **Where the host application does,** such as with its database or with people's devices, the same is a requirement for using Saligan. Saligan can't always check it, so the documentation says so plainly, and shows how to set it up.

A connection that stays inside one computer doesn't count as a network. Each kind of connection is listed in the [design](../../../specs/design/02-names-and-checkpoints.md).

## Alternatives considered

- **Prefer it, but accept a connection without it.** More witnesses run by others could take part. But a connection could then be weaker without anyone noticing, and requiring it later would break setups that already work.
- **Use X25519 alone for now, and add ML-KEM later.** It's supported more widely. But traffic recorded until then would stay exposed.
- **ML-KEM alone.** It's simpler. But it's newer, and a flaw in it would leave nothing to fall back on.
- **Another combination from RFC 10024,** SecP256r1MLKEM768 or SecP384r1MLKEM1024. They suit users whose rules ask for those curves. But X25519MLKEM768 is the only one of the three that the RFC marks as recommended in the official TLS list.

## Consequences

What has to be true once this is built:

- Tests show that a connection offering only other key agreements, or an older version of TLS, is refused on both sides.
- The documentation shows how to set this up for PostgreSQL, and a test connects to a PostgreSQL server that accepts nothing else.
- The TLS library does the key agreement. We write no cryptography of our own.

There is no TLA+ model for this, because it isn't a rule of the ledger.

What it costs, and what could go wrong:

- **A witness that doesn't support it can't be used,** even if it follows the C2SP formats.
- **A host application can break the rule without anyone noticing,** because Saligan can't see how every connection is set up.
- **PostgreSQL doesn't do this by default.** The operator has to [change two settings](https://www.postgresql.org/docs/current/runtime-config-connection.html), and some managed databases may not allow it.
- **Some network equipment may fail on the larger first message,** and the connection then doesn't work.
- **It protects only what is being sent.** It doesn't protect stored data, and doesn't make the ledger more tamper-evident.
- **It doesn't show who is on the other side.** Certificates do that, and how they're signed isn't settled here.
