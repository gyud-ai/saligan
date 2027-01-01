# What a Saligan witness offers

**Proposed.** A Saligan witness is a [C2SP witness](https://c2sp.org/tlog-witness@v1.1.0) that also keeps the register's contents. It signs by C2SP's rules, with [one exception](#handing-over-contents) after a change of keys that it missed. The calls below are extra. Missing contents never stop it from signing, but [closing a register](#closing-an-old-register) does.

They are needed for three things that C2SP's calls have no place for: to hand over the contents, to say what the witness holds, and to close an old register after a restore.

## The calls

`<write>` and `<read>` are the prefixes that C2SP calls the submission and the monitoring prefix. `<origin hash>` is the SHA-256 of the register's name in lowercase hex, as C2SP has it.

**A ledger without a register** is watched directly, and uses the same calls with its own name. But its witnesses never get its events, because those can hold personal details, and a witness keeps what it has. They keep the checkpoints only. The one exception is the entry for a [change of keys](02-names-and-checkpoints.md#changing-the-servers-keys), which has nothing personal in it. A witness refuses any other contents for such a ledger.

| Call | Who uses it | What it does |
| --- | --- | --- |
| `POST <write>/saligan/v1/contents` | The server | Hands over contents, as an [export](10-export.md) |
| `GET <read>/<origin hash>/saligan/v1/state` | The server, and anyone who checks | Says what the witness holds |
| `GET <read>/<origin hash>/saligan/v1/contents?from=<number>` | Anyone who checks | Gives the contents from that entry on, as an export, with every checkpoint and signature line that the witness keeps |
| `POST <write>/saligan/v1/close` | The server, after a restore | Closes the old register and names the new one |

All of them use [the encrypted connection](02-names-and-checkpoints.md#protecting-the-connections) that the rest of Saligan uses. The two `POST` calls also need the server to identify itself, by a means that the witness and the operator agree on, such as a client certificate. Without that, anyone could fill a witness's disk or close a register. Whoever runs the witness sets down which names belong to which server, when they add a register. A call about a name that belongs to somebody else is refused. This is separate from the keys that sign checkpoints, because [those sign nothing else](02-names-and-checkpoints.md#the-checkpoint).

Whoever runs the witness decides who may read the contents. They show how many ledgers there are and how fast they grow, under random codes.

## Handing over contents

1. Before it asks for a signature, the server sends the new entries of the register and the lines of each new round.
2. The witness checks that the file follows the rules, that each event fits its fingerprint, and that the lines of each round give the hash in its entry. It saves them as **waiting**, on the disk, and then answers with its state.
3. The server asks for a signature with C2SP's `add-checkpoint`.
4. When the witness accepts a checkpoint, it computes the root hash from what it has, up to that size. If it matches, the contents are **kept** and never change. If it doesn't, the waiting ones are thrown away.

The witness signs in both cases, as C2SP asks. Its state shows that the contents are missing. The server then sends them again, and the witness checks them against the checkpoint that it already accepted.

Contents may be sent again at any time. What is already kept stays, and a difference is refused.

The same call can bring a witness a checkpoint from a [change of keys](02-names-and-checkpoints.md#changing-the-servers-keys) that it missed, with all four signatures, the entry and the proofs. The witness then moves to the new pair without signing that checkpoint. While the register isn't [closed](#closing-an-old-register), **the checkpoint still counts as accepted:**

- The witness saves it as its newest one, and the size in its [state](#the-state) moves to it.
- Whatever comes next, including a checkpoint from a later change of keys, has to extend it.
- **This is the exception to C2SP's rules.** C2SP compares the old size in a request with the last checkpoint that the witness *signed*. Here the witness compares it with the last one that it *accepted*, and gives that size if it refuses. An implementation that builds on a standard witness has to change this.
- To the server it looks the same as if the witness had signed and the answer was lost. The server doesn't ask for that signature again.

**A server that never sends the contents can still get signatures.** So the checking tool compares each witness's copy with the newest checkpoint that this witness signed, and names the witnesses whose contents don't reach that far.

C2SP has a similar idea in [tlog-mirror](https://c2sp.org/tlog-mirror), where a signature says that the signer holds the log. We don't use it for now. Its only version is 0.1.0, and a mirror would hold the register's fingerprints but not the contents behind them.

## The state

The answer is text, one line for each item and always in this order:

```
saligan/state/v1
<the register's name>
size <size of the newest checkpoint that the witness accepted>
contents <number of the last entry whose contents are kept, 0 if none are, or - for a ledger without a register>
keys <SHA-256 of the server's pair of public keys that it uses, in lowercase hex>
closed-by <the new register's name, or - if it isn't closed>
```

The pair is hashed as in the [change of keys](03-openings-and-register.md#a-change-of-keys). The `keys` line is how a witness says that it [moved to the new pair](02-names-and-checkpoints.md#changing-the-servers-keys).

The state isn't signed. It says what the server should do next, and is no evidence for an auditor. A witness that lies here can say that it moved when it didn't. It is then left with keys that no longer exist, and a person has to give it the new ones.

## Closing an old register

After a restore, the new register asks each witness what it holds, and the witness then [signs nothing more for the old one](05-restarts.md#if-the-register-is-restored). One call does both, so that nothing can come in between. The server sends:

```
saligan/close/v1
<the new register's name>
<an earlier register's name, one line for each on the outside list>
```

The witness:

1. checks that it knows at least one of the earlier names, that every one it knows belongs to the server that is calling, that all names have the same domain and the same family part, and that it hasn't closed the new one already. If any of this fails, it closes nothing;
2. saves, before it answers, that every earlier register in the list is closed, and by which new one. It then accepts the new name with the same keys, as belonging to the same server;
3. answers with the newest checkpoint of each earlier register that it knows, every signature line that it has for it, and any contents that it keeps, as an export.

From then on, it treats the earlier names as unknown when a checkpoint arrives. C2SP's answer to that is "404 Not Found", so the witness still follows the standard. It goes on giving out the old contents.

**A witness that missed a [change of keys](02-names-and-checkpoints.md#changing-the-servers-keys) can still catch up** after it closed the old register. Otherwise it could never check the new one, whose checkpoints have only the new pair. Its [state](#the-state) still shows which pair it uses.

- The server sends what such a witness always needs: the entry that names the new pair, a checkpoint of the old register with all four signatures, and the proofs. They go through the `contents` call, because the old register takes no more checkpoints.
- The witness checks them by the same rules as before. If they pass, it moves to the new pair for the new register too.
- It signs nothing for the old register, and the size in its state stays the same. It saves the checkpoint apart from the ones it signed.
- If it missed several changes in one register, each such checkpoint must extend the one before it, and the first must extend the last one that the witness accepted before closing. So two that contradict each other can't both pass.
- If it missed changes in several registers, it goes through them from the oldest to the newest. Each register is a tree of its own, so a checkpoint never has to extend one of another register. For a register that the witness never saw, the first checkpoint extends nothing. What links the registers is the pair of keys: all four signatures include those of the pair that the witness has reached so far. It accepts such a checkpoint only for a name in the close call, or for the new register itself.
- The server may have lost that checkpoint in the restore. It then takes it from another witness. If nobody has it, a person gives the witness the new pair by another way.

- **The same call again** gets the same answer.
- **A second restore in the middle of the first** needs no rule of its own. The newest register lists all the earlier ones, including one that never held a round.
- **A register that finds itself closed** signs nothing more, and alerts a person. Another server may be using its records.
- **After a theft of the keys** this call isn't enough, because the new register has new keys. A person gives them to the witness [by another way](02-names-and-checkpoints.md#if-a-witness-holds-a-false-checkpoint).

Whoever can identify themselves as the server can still close that server's own register while it is in use. That stops its signatures and shows at once. The register then has to start again.

**A witness that only follows the standard** has no such call. So it can't count toward the witnesses [that must sign](02-names-and-checkpoints.md#witnesses). It may still sign as an extra.

## What isn't modeled

The [model of the register](../../../models/README.md) has a witness that refuses the old register once it has answered the new one. It takes asking and answering as one step. It doesn't cover contents that arrive late or never, a second restore in the middle of closing, a change of keys that a witness missed before closing, a stolen way to identify the server, or witnesses that lie.
